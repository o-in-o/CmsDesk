mod activex;
mod copy;
pub(super) mod tabs;

use super::{
    Handle, Msg, Rect, Result, WS_CHILD, WS_CLIPCHILDREN, WS_OVERLAPPED, WS_TABSTOP, child, create,
    edit_text, monitor_info, position, register, send, set_text, theme, top_window, win,
};
use crate::localization::{self, Translation};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    fs::{self, File},
    io::Read,
    net::Ipv6Addr,
    rc::Rc,
};

pub(super) const TITLE: Translation =
    Translation::new("Remote", "Пульт", "Control remoto", "远程控制", "रिमोट");
const CLASS: &str = "CmsDeskRemote";
const WS_CLIPSIBLINGS: u32 = 0x04000000;
const GWLP_USERDATA: i32 = -21;
const WM_SIZE: u32 = 0x0005;
const WM_COMMAND: u32 = 0x0111;
const WM_TIMER: u32 = 0x0113;
const DISPLAY_TIMER: usize = 1;
const BM_GETCHECK: u32 = 0x00f0;
const BM_SETCHECK: u32 = 0x00f1;
const CONNECT: u16 = 1;
const DISCONNECT: u16 = 2;
const SAVE: u16 = 3;
const FIT: u16 = 4;
const MOVE_WINDOW: u16 = 5;
const FULLSCREEN: u16 = 6;
const MODIFIER: u16 = 10;
const KEY: u16 = 20;
const DEFAULT_PORT: u16 = 3389;

#[link(name = "user32")]
unsafe extern "system" {
    fn GetWindowLongPtrW(hwnd: Handle, index: i32) -> isize;
    fn SetWindowLongPtrW(hwnd: Handle, index: i32, value: isize) -> isize;
    fn IsChild(parent: Handle, hwnd: Handle) -> i32;
}

#[derive(Clone, Copy)]
struct Key {
    label: &'static str,
    scan: u8,
    extended: bool,
    width: i32,
}

impl Key {
    const fn new(label: &'static str, scan: u8, width: i32) -> Self {
        Self {
            label,
            scan,
            extended: false,
            width,
        }
    }

    const fn extended(label: &'static str, scan: u8, width: i32) -> Self {
        Self {
            extended: true,
            ..Self::new(label, scan, width)
        }
    }

    fn lparam(self, release: bool, alt_down: bool) -> i32 {
        (1 | (u32::from(self.scan) << 16)
            | (u32::from(self.extended) << 24)
            | (u32::from(alt_down) << 29)
            | if release { 0xc000_0000 } else { 0 }) as i32
    }
}

const MODIFIERS: [Key; 3] = [
    Key::new("Ctrl", 0x1d, 52),
    Key::new("Alt", 0x38, 48),
    Key::new("Shift", 0x2a, 57),
];
const KEYS: [Key; 13] = [
    Key::new("Esc", 0x01, 37),
    Key::new("Tab", 0x0f, 39),
    Key::new("Enter", 0x1c, 50),
    Key::new("⌫", 0x0e, 37),
    Key::extended("Del", 0x53, 37),
    Key::extended("←", 0x4b, 32),
    Key::extended("↑", 0x48, 32),
    Key::extended("↓", 0x50, 32),
    Key::extended("→", 0x4d, 32),
    Key::new("␣", 0x39, 37),
    Key::new("A", 0x1e, 30),
    Key::new("C", 0x2e, 30),
    Key::new("V", 0x2f, 30),
];

struct Keystrokes {
    releases: [i16; 8],
    data: [i32; 8],
    count: usize,
}

impl Keystrokes {
    fn new(modifiers: [bool; 3], key: Key) -> Self {
        let mut sequence = Self {
            releases: [0; 8],
            data: [0; 8],
            count: 0,
        };
        let mut alt_down = false;
        for (index, modifier) in MODIFIERS.into_iter().enumerate() {
            if modifiers[index] {
                sequence.push(modifier, false, alt_down);
                alt_down |= index == 1;
            }
        }
        sequence.push(key, false, alt_down);
        sequence.push(key, true, alt_down);
        for (index, modifier) in MODIFIERS.into_iter().enumerate().rev() {
            if modifiers[index] {
                sequence.push(modifier, true, alt_down);
                alt_down &= index != 1;
            }
        }
        sequence
    }

    fn push(&mut self, key: Key, release: bool, alt_down: bool) {
        self.releases[self.count] = if release { -1 } else { 0 };
        self.data[self.count] = key.lparam(release, alt_down);
        self.count += 1;
    }

    fn send(&mut self, client: &activex::Client) -> Result<()> {
        client.send_keys(
            &mut self.releases[..self.count],
            &mut self.data[..self.count],
        )
    }
}

struct Settings {
    server: String,
    port: u16,
    user: String,
    fit: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            server: String::new(),
            port: DEFAULT_PORT,
            user: String::new(),
            fit: true,
        }
    }
}

impl Settings {
    fn load() -> Self {
        let mut settings = Self::default();
        let Some(path) = localization::settings_dir().map(|dir| dir.join("rdp-settings.txt"))
        else {
            return settings;
        };
        let mut data = String::new();
        if !File::open(path)
            .and_then(|file| file.take(4097).read_to_string(&mut data))
            .is_ok_and(|count| count <= 4096)
        {
            return settings;
        }
        for line in data.lines() {
            if let Some((key, value)) = line.split_once('=') {
                match key {
                    "server" => settings.server = value.to_owned(),
                    "port" => settings.port = parse_port(value).unwrap_or(DEFAULT_PORT),
                    "user" => settings.user = value.to_owned(),
                    "fit" => settings.fit = value != "0",
                    _ => (),
                }
            }
        }
        settings
    }

    fn save(&self) -> Result<()> {
        let dir = localization::settings_dir().ok_or("LOCALAPPDATA")?;
        fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
        let data = format!(
            "server={}\nport={}\nuser={}\nfit={}\n",
            self.server,
            self.port,
            self.user,
            u8::from(self.fit)
        );
        win::save_file(&dir.join("rdp-settings.txt"), data.as_bytes())
    }
}

fn parse_port(input: &str) -> Option<u16> {
    input.parse().ok().filter(|&port| port != 0)
}

fn server_name(input: &str) -> Option<&str> {
    let address = input.trim();
    let ipv6 = address
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(address);
    if ipv6.parse::<Ipv6Addr>().is_ok() {
        return Some(ipv6);
    }
    (!address.is_empty()
        && address
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '.' | '-' | '_')))
    .then_some(address)
}

struct Field {
    label: Handle,
    input: Handle,
}

impl Field {
    fn new(
        parent: Handle,
        label: Translation,
        value: &str,
        limit: usize,
        numeric: bool,
    ) -> Result<Self> {
        let label = child(parent, "STATIC", label.get(), 0x4000, 0)?;
        let input = child(
            parent,
            "EDIT",
            value,
            WS_TABSTOP | 0x00800080 | if numeric { 0x2000 } else { 0 },
            0,
        )?;
        send(input, 0x00c5, limit, 0); // EM_SETLIMITTEXT
        theme::apply_font(label, false);
        theme::field(input, false, true);
        Ok(Self { label, input })
    }
}

enum Session {
    Connecting(activex::Client),
    Connected(activex::Client),
}

impl Session {
    fn client(&self) -> &activex::Client {
        match self {
            Self::Connecting(client) | Self::Connected(client) => client,
        }
    }
}

struct Panel {
    window: Handle,
    editor: Handle,
    move_window: Option<Handle>,
    detached: Cell<bool>,
    server: Field,
    port: Field,
    user: Field,
    fit: Handle,
    save: Handle,
    connect: Handle,
    disconnect: Handle,
    fullscreen_button: Handle,
    fullscreen: bool,
    status: Handle,
    status_translation: Cell<Option<Translation>>,
    modifiers: [Handle; MODIFIERS.len()],
    keys: [Handle; KEYS.len()],
    generation: usize,
    session: Option<Session>,
    desktop: Rect,
    last_display_size: Option<(i32, i32)>,
    dpi: i32,
}

impl Panel {
    fn new(window: Handle, editor: Handle) -> Result<Self> {
        let settings = Settings::load();
        let button = |title, id| -> Result<Handle> {
            let control = child(window, "BUTTON", title, WS_TABSTOP, id)?;
            theme::button(control, id == CONNECT);
            Ok(control)
        };
        let server = Field::new(window, copy::SERVER, &settings.server, 255, false)?;
        let port = Field::new(window, copy::PORT, &settings.port.to_string(), 5, true)?;
        let user = Field::new(window, copy::USER, &settings.user, 256, false)?;
        let connect = button(copy::CONNECT.get(), CONNECT)?;
        let disconnect = button(copy::DISCONNECT.get(), DISCONNECT)?;
        let fullscreen_button = button(copy::FULLSCREEN.get(), FULLSCREEN)?;
        let save = button(copy::SAVE.get(), SAVE)?;
        let move_window = (editor != 0)
            .then(|| button(copy::DETACH.get(), MOVE_WINDOW))
            .transpose()?;
        let fit = child(window, "BUTTON", copy::FIT.get(), WS_TABSTOP | 3, FIT)?;
        theme::button(fit, false);
        send(fit, BM_SETCHECK, usize::from(settings.fit), 0);
        let mut modifiers = [0; MODIFIERS.len()];
        for (index, key) in MODIFIERS.iter().enumerate() {
            modifiers[index] = child(
                window,
                "BUTTON",
                key.label,
                WS_TABSTOP | 3 | 0x1000,
                MODIFIER + index as u16,
            )?;
            theme::button(modifiers[index], false);
        }
        let mut keys = [0; KEYS.len()];
        for (index, key) in KEYS.iter().enumerate() {
            keys[index] = button(key.label, KEY + index as u16)?;
        }
        let panel = Self {
            window,
            editor,
            move_window,
            detached: Cell::new(false),
            server,
            port,
            user,
            fit,
            save,
            connect,
            disconnect,
            fullscreen_button,
            fullscreen: false,
            status: child(window, "STATIC", copy::IDLE.get(), 0x4000, 0)?,
            status_translation: Cell::new(Some(copy::IDLE)),
            modifiers,
            keys,
            generation: 0,
            session: None,
            desktop: Rect::default(),
            last_display_size: None,
            dpi: 0,
        };
        theme::apply_font(panel.status, false);
        panel.update_controls();
        Ok(panel)
    }

    fn layout(&mut self) {
        let Ok(area) = win::rect(self.window, true) else {
            return;
        };
        let dpi = theme::scale(self.window, 96);
        if self.dpi != dpi {
            self.dpi = dpi;
            for field in [&self.server, &self.port, &self.user] {
                theme::apply_font(field.label, false);
                theme::field(field.input, false, true);
            }
            for control in [
                self.connect,
                self.disconnect,
                self.fullscreen_button,
                self.save,
                self.fit,
                self.status,
            ]
            .into_iter()
            .chain(self.move_window)
            .chain(self.keys)
            .chain(self.modifiers)
            {
                theme::apply_font(control, false);
            }
        }
        let d = |value| value * dpi / 96;
        let right = area.right - d(12);
        let left = d(12);
        let width = (right - left).max(0);
        let server_width = (width - d(74)).max(0) * 3 / 5;
        let user_left = left + server_width + d(74);
        for (field, x, w) in [
            (&self.server, left, server_width),
            (&self.port, left + server_width + d(8), d(58)),
            (&self.user, user_left, right - user_left),
        ] {
            position(field.label, x, d(8), w, d(17));
            position(field.input, x, d(27), w, d(24));
        }
        let mut x = left;
        let mut button_y = 59;
        for (control, w) in [
            (self.connect, 110),
            (self.disconnect, 153),
            (self.fullscreen_button, 146),
            (self.save, 148),
        ]
        .into_iter()
        .chain(self.move_window.map(|button| (button, 198)))
        {
            if x > left && x + d(w) > right {
                x = left;
                button_y += 31;
            }
            position(control, x, d(button_y), d(w), d(26));
            x += d(w + 6);
        }
        let fit_on_row = right - x >= d(230);
        let fit_y = if fit_on_row { button_y } else { button_y + 31 };
        position(
            self.fit,
            if fit_on_row { x } else { left },
            d(fit_y),
            if fit_on_row { right - x } else { width },
            d(26),
        );
        let status_y = fit_y + 33;
        position(self.status, left, d(status_y), width, d(34));

        let mut rows = Vec::new();
        let mut x = left;
        let mut row = 0;
        for (key, control) in MODIFIERS
            .into_iter()
            .zip(self.modifiers)
            .chain(KEYS.into_iter().zip(self.keys))
        {
            if x > left && x + d(key.width) > right {
                x = left;
                row += 1;
            }
            rows.push((control, x, row, d(key.width)));
            x += d(key.width) + d(4);
        }
        let keyboard_top = (area.bottom - d(12) - d(31) * (row + 1)).max(d(status_y + 35));
        for (control, x, row, w) in rows {
            position(control, x, keyboard_top + d(31) * row, w, d(27));
        }
        let previous_size = self.viewport_size();
        self.desktop = Rect {
            left,
            top: d(status_y + 34),
            right,
            bottom: keyboard_top - d(7),
        };
        if !self.fullscreen
            && let Some(session) = &self.session
        {
            self.place_desktop(session.client().window());
        }
        if self.viewport_size() != previous_size {
            self.queue_display_resize();
        }
    }

    fn place_desktop(&self, view: Handle) {
        let r = self.desktop;
        position(view, r.left, r.top, r.width(), r.height());
        unsafe { win::ShowWindow(view, 8) };
    }

    fn viewport_size(&self) -> (i32, i32) {
        (self.desktop.width(), self.desktop.height())
    }

    fn fit_enabled(&self) -> bool {
        send(self.fit, BM_GETCHECK, 0, 0) == 1
    }

    fn display_target(&self) -> Option<(i32, i32)> {
        let (width, height) = if self.fullscreen {
            let monitor = monitor_info(self.window)?.bounds;
            (monitor.width(), monitor.height())
        } else {
            self.viewport_size()
        };
        if width < 200
            || height < 200
            || !self.fit_enabled()
            || !matches!(self.session, Some(Session::Connected(_)))
        {
            return None;
        }
        let size = activex::desktop_size(width, height);
        (self.last_display_size != Some(size)).then_some(size)
    }

    fn queue_display_resize(&self) {
        if self.display_target().is_some() {
            // Replace the timer while the user is still dragging the window edge.
            unsafe { win::SetTimer(self.window, DISPLAY_TIMER, 220, std::ptr::null()) };
        }
    }

    fn sync_display(&mut self) {
        unsafe { win::KillTimer(self.window, DISPLAY_TIMER) };
        if let Some(size) = self.display_target()
            && let Some(Session::Connected(client)) = &self.session
        {
            self.last_display_size = Some(size);
            self.status_text(if client.resize_desktop(size).is_ok() {
                copy::CONNECTED
            } else {
                copy::RESIZE_FAILED
            });
        }
    }

    fn change_fit(&mut self) -> Result<()> {
        if let Some(Session::Connected(client)) = &self.session {
            let fit = self.fit_enabled();
            if let Err(error) = client.set_smart_sizing(fit) {
                send(self.fit, BM_SETCHECK, usize::from(!fit), 0);
                return Err(copy::FIT_FAILED.with(error));
            }
            if fit {
                self.last_display_size = None;
                self.queue_display_resize();
            } else {
                unsafe { win::KillTimer(self.window, DISPLAY_TIMER) };
            }
            self.status_text(copy::CONNECTED);
        }
        Ok(())
    }

    fn settings(&self) -> Result<Settings> {
        let server = edit_text(self.server.input, 255)?;
        let server = if server.trim().is_empty() {
            ""
        } else {
            server_name(&server).ok_or(copy::INVALID_SERVER.get())?
        };
        let port = parse_port(&edit_text(self.port.input, 5)?).ok_or(copy::INVALID_PORT.get())?;
        let user = edit_text(self.user.input, 256)?;
        if user.contains(['\r', '\n', '\0']) {
            return Err(copy::USER.get().into());
        }
        Ok(Settings {
            server: server.to_owned(),
            port,
            user,
            fit: self.fit_enabled(),
        })
    }

    fn update_controls(&self) {
        let idle = self.session.is_none();
        let connected = matches!(self.session, Some(Session::Connected(_)));
        for control in [
            self.server.input,
            self.port.input,
            self.user.input,
            self.connect,
        ] {
            unsafe { win::EnableWindow(control, i32::from(idle)) };
        }
        for control in [self.fit, self.save] {
            unsafe { win::EnableWindow(control, i32::from(idle || connected)) };
        }
        if let Some(button) = self.move_window {
            unsafe { win::EnableWindow(button, i32::from(idle || connected)) };
        }
        unsafe { win::EnableWindow(self.disconnect, i32::from(!idle)) };
        set_text(
            self.disconnect,
            if matches!(self.session, Some(Session::Connecting(_))) {
                copy::CANCEL.get()
            } else {
                copy::DISCONNECT.get()
            },
        );
        for control in [self.fullscreen_button]
            .into_iter()
            .chain(self.modifiers)
            .chain(self.keys)
        {
            unsafe { win::EnableWindow(control, i32::from(connected)) };
        }
    }

    fn status(&self, message: &str) {
        self.status_translation.set(None);
        set_text(self.status, message);
    }

    fn status_text(&self, message: Translation) {
        self.status(message.get());
        self.status_translation.set(Some(message));
    }

    fn localize(&self) {
        for (control, label) in [
            (self.server.label, copy::SERVER),
            (self.port.label, copy::PORT),
            (self.user.label, copy::USER),
            (self.connect, copy::CONNECT),
            (self.fullscreen_button, copy::FULLSCREEN),
            (self.fit, copy::FIT),
            (self.save, copy::SAVE),
        ] {
            set_text(control, label.get());
        }
        if let Some(message) = self.status_translation.get() {
            self.status_text(message);
        }
        self.update_controls();
        self.update_window_button();
    }

    fn update_window_button(&self) {
        if let Some(button) = self.move_window {
            let label = if self.detached.get() {
                copy::ATTACH
            } else {
                copy::DETACH
            };
            set_text(button, label.get());
        }
    }

    fn reset_modifiers(&self) {
        for button in self.modifiers {
            send(button, BM_SETCHECK, 0, 0);
        }
    }

    fn connect(&mut self) -> Result<()> {
        if self.session.is_some() {
            return Ok(());
        }
        let settings = self.settings()?;
        if settings.server.is_empty() {
            unsafe { win::SetFocus(self.server.input) };
            return Err(copy::INVALID_SERVER.get().into());
        }
        self.generation = next_generation();
        let (width, height) = self.viewport_size();
        let client = (|| {
            let client = activex::Client::new(self.window, self.generation)?;
            self.place_desktop(client.window());
            client.configure(
                &settings.server,
                settings.port,
                &settings.user,
                settings.fit,
                (width, height),
            )?;
            client.connect()?;
            Ok::<_, String>(client)
        })()
        .map_err(|error| copy::FAILED.with(error))?;
        self.last_display_size = Some(activex::desktop_size(width, height));
        self.session = Some(Session::Connecting(client));
        self.update_controls();
        unsafe { win::SetFocus(self.disconnect) };
        self.status_text(copy::CONNECTING);
        Ok(())
    }

    fn disconnect(&mut self) {
        unsafe { win::KillTimer(self.window, DISPLAY_TIMER) };
        self.fullscreen = false;
        if let Some(session) = self.session.take() {
            session.client().disconnect();
            drop(session);
        }
        self.reset_modifiers();
        self.update_controls();
        self.status_text(copy::DISCONNECTED);
    }

    fn event(&mut self, generation: usize, packet: isize) {
        if generation != self.generation {
            return;
        }
        let event = (packet as u64 >> 32) as i32;
        let code = packet as u32;
        let Some(session) = self.session.take() else {
            return;
        };
        match (event, session) {
            (activex::LOGIN_COMPLETE, Session::Connecting(client)) => {
                self.session = Some(Session::Connected(client));
                self.status_text(copy::CONNECTED);
                self.queue_display_resize();
            }
            (activex::DISCONNECTED | activex::FATAL_ERROR, session) => {
                unsafe { win::KillTimer(self.window, DISPLAY_TIMER) };
                self.fullscreen = false;
                let message = if event == activex::DISCONNECTED {
                    session.client().disconnect_message(code)
                } else {
                    None
                };
                let status =
                    message.unwrap_or_else(|| copy::FAILED.with(format_args!("0x{code:X}")));
                drop(session);
                self.reset_modifiers();
                self.status(&status);
            }
            (activex::ENTER_FULLSCREEN | activex::LEAVE_FULLSCREEN, Session::Connected(client)) => {
                self.fullscreen = event == activex::ENTER_FULLSCREEN;
                self.reset_modifiers();
                if !self.fullscreen {
                    self.place_desktop(client.window());
                }
                self.session = Some(Session::Connected(client));
                self.queue_display_resize();
            }
            (_, session) => self.session = Some(session),
        }
        self.update_controls();
    }

    fn command(&mut self, id: u16) -> Result<()> {
        match id {
            CONNECT => self.connect(),
            DISCONNECT => {
                self.disconnect();
                unsafe { win::SetFocus(self.connect) };
                Ok(())
            }
            FIT => self.change_fit(),
            FULLSCREEN => {
                if let Some(Session::Connected(client)) = &self.session {
                    client
                        .set_fullscreen(true)
                        .map_err(|error| copy::FULLSCREEN_FAILED.with(error))?;
                }
                Ok(())
            }
            MOVE_WINDOW if self.editor != 0 => win::require(
                unsafe {
                    win::PostMessageW(self.editor, tabs::MOVE_PANEL, self.window as usize, 0)
                } != 0,
                "PostMessageW",
            ),
            SAVE if !matches!(self.session, Some(Session::Connecting(_))) => {
                self.settings()?
                    .save()
                    .map_err(|error| copy::SAVE_FAILED.with(error))?;
                self.status_text(copy::SAVED);
                Ok(())
            }
            id if let Some(&key) = id
                .checked_sub(KEY)
                .and_then(|index| KEYS.get(index as usize)) =>
            {
                if let Some(Session::Connected(client)) = &self.session {
                    let modifiers = self
                        .modifiers
                        .map(|button| send(button, BM_GETCHECK, 0, 0) == 1);
                    self.reset_modifiers();
                    Keystrokes::new(modifiers, key)
                        .send(client)
                        .map_err(|error| copy::SEND_FAILED.with(error))?;
                    self.status_text(copy::CONNECTED);
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
}

fn next_generation() -> usize {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static GENERATION: AtomicUsize = AtomicUsize::new(1);
    GENERATION.fetch_add(1, Ordering::Relaxed)
}

struct WindowState {
    panel: RefCell<Panel>,
    events: RefCell<VecDeque<(usize, isize)>>,
    layout_pending: Cell<bool>,
    locale_pending: Cell<bool>,
}

fn attach(window: Handle, editor: Handle) -> Result<()> {
    let mut panel = Panel::new(window, editor)?;
    panel.layout();
    let data = Rc::into_raw(Rc::new(WindowState {
        panel: RefCell::new(panel),
        events: RefCell::default(),
        layout_pending: Cell::new(false),
        locale_pending: Cell::new(false),
    }));
    unsafe { SetWindowLongPtrW(window, GWLP_USERDATA, data as isize) };
    Ok(())
}

fn panel_data(window: Handle) -> Option<Rc<WindowState>> {
    let pointer = unsafe { GetWindowLongPtrW(window, GWLP_USERDATA) } as *const WindowState;
    if pointer.is_null() {
        return None;
    }
    unsafe {
        Rc::increment_strong_count(pointer);
        Some(Rc::from_raw(pointer))
    }
}

fn localize_panel(window: Handle) {
    if let Some(state) = panel_data(window) {
        if let Ok(panel) = state.panel.try_borrow() {
            panel.localize();
        } else {
            state.locale_pending.set(true);
        }
    }
}

unsafe extern "system" fn panel_proc(window: Handle, message: u32, w: usize, l: isize) -> isize {
    if let Some(result) = theme::paint_window(window, message, w, l) {
        return result;
    }
    if message == 2 {
        let pointer = unsafe { SetWindowLongPtrW(window, GWLP_USERDATA, 0) } as *const WindowState;
        if !pointer.is_null() {
            let panel = unsafe { Rc::from_raw(pointer) };
            if let Ok(mut panel) = panel.panel.try_borrow_mut() {
                panel.disconnect();
            }
        }
        return 0;
    }
    let button_click = message == WM_COMMAND && w >> 16 == 0 && l != 0;
    let display_timer = message == WM_TIMER && w == DISPLAY_TIMER;
    // Default handling of WM_WINDOWPOSCHANGED sends WM_SIZE synchronously.
    // Delegate it before borrowing the panel so the nested layout can run.
    if !button_click && !display_timer && !matches!(message, WM_SIZE | activex::WM_EVENT) {
        return unsafe { win::DefWindowProcW(window, message, w, l) };
    }
    let Some(state) = panel_data(window) else {
        return unsafe { win::DefWindowProcW(window, message, w, l) };
    };
    if message == WM_SIZE {
        state.layout_pending.set(true);
    } else if message == activex::WM_EVENT {
        state.events.borrow_mut().push_back((w, l));
    }
    if let Ok(mut panel) = state.panel.try_borrow_mut() {
        if button_click && let Err(error) = panel.command(w as u16) {
            panel.status(&error);
        }
        if display_timer {
            panel.sync_display();
        }
        // COM can deliver a resize or session event in a nested message loop.
        loop {
            if state.locale_pending.replace(false) {
                panel.localize();
            }
            if state.layout_pending.replace(false) {
                panel.layout();
            }
            let event = state.events.borrow_mut().pop_front();
            if let Some((generation, packet)) = event {
                panel.event(generation, packet);
            } else if !state.layout_pending.get() {
                break;
            }
        }
    }
    0
}

pub(super) fn embedded(parent: Handle) -> Result<Handle> {
    register(CLASS, panel_proc, 16, 0)?;
    let window = create(
        parent,
        CLASS,
        "",
        WS_CHILD | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
        0,
    )?;
    if let Err(error) = attach(window, parent) {
        unsafe { win::DestroyWindow(window) };
        return Err(error);
    }
    Ok(window)
}

unsafe extern "system" fn standalone_proc(
    window: Handle,
    message: u32,
    w: usize,
    l: isize,
) -> isize {
    if message == 2 {
        unsafe {
            panel_proc(window, message, w, l);
            win::PostQuitMessage(0);
        }
        return 0;
    }
    frame_size_message(window, message, l)
        .unwrap_or_else(|| unsafe { panel_proc(window, message, w, l) })
}

fn frame_size_message(window: Handle, message: u32, l: isize) -> Option<isize> {
    match message {
        0x24 => {
            let points = unsafe { &mut *(l as *mut [win::Point; 5]) };
            let dpi = unsafe { win::GetDpiForWindow(window) }.max(96) as i32;
            points[3].x = 640 * dpi / 96;
            points[3].y = 390 * dpi / 96;
        }
        0x02e0 => {
            let r = unsafe { &*(l as *const Rect) };
            position(window, r.left, r.top, r.width(), r.height());
        }
        _ => return None,
    }
    Some(0)
}

pub(crate) fn start() -> Result<()> {
    const CLASS: &str = "CmsDeskRemoteStandalone";
    register(CLASS, standalone_proc, 16, 0)?;
    let window = top_window(
        CLASS,
        &format!("{} — CmsDesk", TITLE.get()),
        0,
        1050,
        670,
        WS_OVERLAPPED | WS_CLIPCHILDREN,
    )?;
    if let Err(error) = attach(window, 0) {
        unsafe { win::DestroyWindow(window) };
        return Err(error);
    }
    unsafe { win::ShowWindow(window, 5) };
    let mut message = Msg::default();
    loop {
        let result = unsafe { win::GetMessageW(&mut message, 0, 0, 0) };
        if result == 0 {
            return Ok(());
        }
        win::require(result > 0, "GetMessageW")?;
        if preprocess(window, &mut message) {
            continue;
        }
        unsafe {
            win::TranslateMessage(&message);
            win::DispatchMessageW(&message);
        }
    }
}

pub(super) fn preprocess(window: Handle, message: &mut Msg) -> bool {
    if !has_input(window, message.hwnd) {
        return false;
    }
    let Some(data) = panel_data(window) else {
        return false;
    };
    let host = data.panel.try_borrow().ok().and_then(|panel| {
        panel
            .session
            .as_ref()
            .map(|session| session.client().window())
    });
    if host.is_some_and(|host| has_input(host, message.hwnd)) {
        return false;
    }
    // Use normal Win32 keyboard navigation for the settings and buttons.
    if message.message == 0x100 && message.w == 9 {
        return unsafe { win::IsDialogMessageW(window, message) } != 0;
    }
    false
}

pub(super) fn has_input(window: Handle, target: Handle) -> bool {
    window != 0 && (window == target || unsafe { IsChild(window, target) } != 0)
}

fn set_detached(window: Handle, detached: bool) {
    if let Some(state) = panel_data(window)
        && let Ok(panel) = state.panel.try_borrow()
    {
        panel.detached.set(detached);
        panel.update_window_button();
    }
}

pub(super) fn focus(window: Handle) {
    if let Some(data) = panel_data(window)
        && let Ok(panel) = data.panel.try_borrow()
    {
        let control = if panel.session.is_some() {
            panel.disconnect
        } else {
            panel.server.input
        };
        unsafe { win::SetFocus(control) };
    }
}

pub(super) fn reset_modifiers(window: Handle) {
    if let Some(data) = panel_data(window)
        && let Ok(panel) = data.panel.try_borrow()
    {
        panel.reset_modifiers();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetKeyboardState(keys: &mut [u8; 256]) -> i32;
        fn SetKeyboardState(keys: &[u8; 256]) -> i32;
        fn IsWindowEnabled(window: Handle) -> i32;
    }

    #[test]
    fn ctrl_a_selects_text_in_each_remote_setting() {
        let owner = create(0, "STATIC", "", WS_OVERLAPPED, 0).unwrap();
        let panel = embedded(owner).unwrap();
        let state = panel_data(panel).unwrap();
        let fields = {
            let state = state.panel.borrow();
            [state.server.input, state.port.input, state.user.input]
        };
        let mut original = [0; 256];
        assert_ne!(unsafe { GetKeyboardState(&mut original) }, 0);
        let mut ctrl = original;
        ctrl[0x11] = 0x80;
        ctrl[0x12] = 0;
        assert_ne!(unsafe { SetKeyboardState(&ctrl) }, 0);
        let selections = fields.map(|field| {
            set_text(field, "1234");
            send(field, super::super::EM_SETSEL, 2, 2);
            send(field, 0x0100, usize::from(b'A'), 1);
            send(field, 0x0102, 1, 1);
            (send(field, 0x00b0, 0, 0), edit_text(field, 10).unwrap())
        });
        unsafe {
            SetKeyboardState(&original);
            win::DestroyWindow(owner);
        }
        assert_eq!(
            selections,
            std::array::from_fn(|_| (4 << 16, "1234".into()))
        );
    }

    #[test]
    fn chord_releases_modifiers_in_reverse_order() {
        let chord = Keystrokes::new([true, true, true], Key::extended("←", 0x4b, 32));
        assert_eq!(chord.count, 8);
        assert_eq!(chord.releases, [0, 0, 0, 0, -1, -1, -1, -1]);
        assert_eq!(
            chord.data.map(|data| (data >> 16) as u8),
            [0x1d, 0x38, 0x2a, 0x4b, 0x4b, 0x2a, 0x38, 0x1d],
        );
        assert_eq!(chord.data[3] & 0x2100_0000, 0x2100_0000);
        assert_eq!(chord.data[4] as u32 & 0xe100_0000, 0xe100_0000);
    }

    #[test]
    fn windows_rdp_control_can_be_embedded_and_configured() {
        let owner = create(0, "STATIC", "", WS_OVERLAPPED, 0).unwrap();
        let panel = embedded(owner).unwrap();
        position(panel, 0, 0, 900, 600);
        let generation = next_generation();
        let client = activex::Client::new(panel, generation).unwrap();
        let host = client.window();
        assert_ne!(unsafe { IsChild(panel, host) }, 0);
        client
            .configure("127.0.0.1", 3390, "Test", true, (960, 540))
            .unwrap();
        assert!(client.fullscreen_is_configured().unwrap());
        let state = panel_data(panel).unwrap();
        let disconnect_button = {
            let mut state = state.panel.borrow_mut();
            state.generation = generation;
            state.session = Some(Session::Connecting(client));
            state.update_controls();
            state.disconnect
        };
        send(panel, 0x111, DISCONNECT.into(), disconnect_button);
        assert!(state.panel.borrow().session.is_none());
        assert_eq!(unsafe { win::IsWindow(host) }, 0);
        unsafe { win::DestroyWindow(owner) };
        assert!(panel_data(panel).is_none());
    }

    #[test]
    fn connected_display_settings_remain_available_after_resize() {
        let owner = create(0, "STATIC", "", WS_OVERLAPPED, 0).unwrap();
        let window = embedded(owner).unwrap();
        position(window, 0, 34, 960, 600);
        let state = panel_data(window).unwrap();
        let client = activex::Client::new(window, next_generation()).unwrap();
        assert!(client.display_resize_is_available());
        let (initial_size, fit, save, server) = {
            let mut panel = state.panel.borrow_mut();
            let size = panel.viewport_size();
            client.configure("127.0.0.1", 3389, "", true, size).unwrap();
            panel.last_display_size = Some(activex::desktop_size(size.0, size.1));
            send(panel.fit, BM_SETCHECK, 1, 0);
            panel.session = Some(Session::Connected(client));
            panel.update_controls();
            (size, panel.fit, panel.save, panel.server.input)
        };
        assert_ne!(unsafe { IsWindowEnabled(fit) }, 0);
        assert_ne!(unsafe { IsWindowEnabled(save) }, 0);
        assert_eq!(unsafe { IsWindowEnabled(server) }, 0);
        assert_eq!(state.panel.borrow().display_target(), None);

        position(window, 0, 34, 1441, 800);
        let panel = state.panel.borrow();
        assert!(panel.viewport_size().0 > initial_size.0);
        let (width, height) = panel.viewport_size();
        assert_eq!(panel.display_target(), Some((width & !1, height)));
        drop(panel);

        send(fit, BM_SETCHECK, 0, 0);
        send(window, WM_COMMAND, FIT.into(), fit);
        {
            let panel = state.panel.borrow();
            assert_eq!(panel.display_target(), None);
            let client = panel.session.as_ref().unwrap().client();
            assert!(!client.smart_sizing().unwrap());
        }
        unsafe { win::DestroyWindow(owner) };
    }

    #[test]
    fn fullscreen_events_use_monitor_bounds_and_restore_the_viewport() {
        let owner = create(0, "STATIC", "", WS_OVERLAPPED, 0).unwrap();
        let window = embedded(owner).unwrap();
        position(window, 0, 34, 960, 600);
        let state = panel_data(window).unwrap();
        let generation = next_generation();
        let client = activex::Client::new(window, generation).unwrap();
        let host = client.window();
        let button = {
            let mut panel = state.panel.borrow_mut();
            assert_eq!(unsafe { IsWindowEnabled(panel.fullscreen_button) }, 0);
            send(panel.fit, BM_SETCHECK, 1, 0);
            panel.generation = generation;
            panel.session = Some(Session::Connected(client));
            panel.update_controls();
            panel.fullscreen_button
        };
        assert_ne!(unsafe { IsWindowEnabled(button) }, 0);

        let set_mode = |event| {
            send(
                window,
                activex::WM_EVENT,
                generation,
                (i64::from(event) << 32) as isize,
            )
        };
        set_mode(activex::ENTER_FULLSCREEN);
        let monitor = monitor_info(window).unwrap().bounds;
        assert_eq!(
            state.panel.borrow().display_target(),
            Some(activex::desktop_size(monitor.width(), monitor.height()))
        );
        position(window, 0, 34, 1000, 650);
        set_mode(activex::LEAVE_FULLSCREEN);
        {
            let panel = state.panel.borrow();
            let (width, height) = panel.viewport_size();
            assert_eq!(
                panel.display_target(),
                Some(activex::desktop_size(width, height))
            );
            assert_eq!(panel.session.as_ref().unwrap().client().window(), host);
            assert_eq!(win::rect(host, true).unwrap().width(), width);
        }
        unsafe { win::DestroyWindow(owner) };
    }

    #[test]
    fn resizing_embedded_remote_lays_out_its_controls() {
        let owner = create(0, "STATIC", "", WS_OVERLAPPED, 0).unwrap();
        let panel = embedded(owner).unwrap();
        position(panel, 0, 34, 960, 600);
        let state = panel_data(panel).unwrap();
        let (server, user, modifier, last_key) = {
            let state = state.panel.borrow();
            (
                state.server.input,
                state.user.input,
                state.modifiers[0],
                state.keys[KEYS.len() - 1],
            )
        };
        let wide = [
            win::rect(server, true).unwrap().width(),
            win::rect(user, true).unwrap().width(),
            win::rect(modifier, false).unwrap().top,
            win::rect(last_key, false).unwrap().top,
        ];
        position(panel, 0, 34, 640, 360);
        let narrow = [
            win::rect(server, true).unwrap().width(),
            win::rect(user, true).unwrap().width(),
            win::rect(modifier, false).unwrap().top,
            win::rect(last_key, false).unwrap().top,
        ];
        unsafe { win::DestroyWindow(owner) };
        assert!(
            wide[0] > narrow[0] && narrow[0] > 200,
            "{wide:?}, {narrow:?}"
        );
        assert!(
            wide[1] > narrow[1] && narrow[1] > 160,
            "{wide:?}, {narrow:?}"
        );
        assert_eq!(wide[2], wide[3]);
        assert!(
            narrow[2] < narrow[3] && narrow[3] < wide[3],
            "{wide:?}, {narrow:?}"
        );
    }
}
