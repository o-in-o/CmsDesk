use super::keys::{KEYS, Keystrokes, MODIFIERS};
use super::*;
use crate::theme;

pub(super) struct Panel {
    pub(super) window: Handle,
    pub(super) editor: Handle,
    pub(super) move_window: Option<Handle>,
    pub(super) detached: Cell<bool>,
    pub(super) server: Field,
    pub(super) port: Field,
    pub(super) user: Field,
    pub(super) fit: Handle,
    pub(super) save: Handle,
    pub(super) connect: Handle,
    pub(super) disconnect: Handle,
    pub(super) fullscreen_button: Handle,
    pub(super) fullscreen: bool,
    pub(super) status: Handle,
    pub(super) status_translation: Cell<Option<Translation>>,
    pub(super) modifiers: [Handle; MODIFIERS.len()],
    pub(super) keys: [Handle; KEYS.len()],
    pub(super) generation: usize,
    pub(super) session: Option<Session>,
    pub(super) desktop: Rect,
    pub(super) last_display_size: Option<(i32, i32)>,
    pub(super) dpi: i32,
}
impl Panel {
    pub(super) fn new(window: Handle, editor: Handle) -> Result<Self> {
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

    pub(super) fn layout(&mut self) {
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

    pub(super) fn place_desktop(&self, view: Handle) {
        let r = self.desktop;
        position(view, r.left, r.top, r.width(), r.height());
        unsafe { win::ShowWindow(view, 8) };
    }

    pub(super) fn viewport_size(&self) -> (i32, i32) {
        (self.desktop.width(), self.desktop.height())
    }

    pub(super) fn fit_enabled(&self) -> bool {
        send(self.fit, BM_GETCHECK, 0, 0) == 1
    }

    pub(super) fn update_controls(&self) {
        let idle = self.session.is_none();
        let connected = self.session.as_ref().is_some_and(Session::connected);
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
            if self.session.as_ref().is_some_and(Session::connecting) {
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

    pub(super) fn status(&self, message: &str) {
        self.status_translation.set(None);
        set_text(self.status, message);
    }

    pub(super) fn status_text(&self, message: Translation) {
        self.status(message.get());
        self.status_translation.set(Some(message));
    }

    pub(super) fn localize(&self) {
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

    pub(super) fn update_window_button(&self) {
        if let Some(button) = self.move_window {
            let label = if self.detached.get() {
                copy::ATTACH
            } else {
                copy::DETACH
            };
            set_text(button, label.get());
        }
    }

    pub(super) fn reset_modifiers(&self) {
        for button in self.modifiers {
            send(button, BM_SETCHECK, 0, 0);
        }
    }

    pub(super) fn command(&mut self, id: u16) -> Result<()> {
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
