use crate::localization::{self, Locale, Translation, text};
use crate::{
    language::{self, MAX_SOURCE, Result},
    modules,
    protocol::Request,
    recorder,
    vm::Control,
    win::{self, Handle, Msg, Rect},
};
#[path = "editor_view.rs"]
mod editor_view;
use editor_view::{OUTLINE, REFRESH, View};
#[path = "editor_search.rs"]
mod editor_search;
use editor_search::Search;
#[path = "editor_flow.rs"]
mod editor_flow;
#[path = "recent_files.rs"]
mod recent_files;
use recent_files::{LIMIT as RECENT_LIMIT, RecentFiles};
#[path = "recovery.rs"]
mod recovery;
#[path = "remote/mod.rs"]
pub(crate) mod remote;
#[path = "theme.rs"]
mod theme;
#[path = "tray.rs"]
mod tray;
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    io::{BufRead, BufReader, Write},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, Stdio},
    ptr,
    sync::{
        OnceLock,
        mpsc::{self, Receiver, TryRecvError},
    },
    time::{Duration, Instant},
};
use tray::Tray;

const WS_VISIBLE: u32 = 0x10000000;
const WS_CHILD: u32 = 0x40000000;
const WS_TABSTOP: u32 = 0x00010000;
const WS_BORDER: u32 = 0x00800000;
const WS_VSCROLL: u32 = 0x00200000;
const WS_HSCROLL: u32 = 0x00100000;
const WS_CLIPCHILDREN: u32 = 0x02000000;
const WS_OVERLAPPED: u32 = 0x00cf0000;
const EM_REPLACESEL: u32 = 0x00c2;
const EM_SETREADONLY: u32 = 0x00cf;
const EM_SETSEL: u32 = 0x00b1;
const EM_UNDO: u32 = 0x00c7;
const EM_EMPTYUNDOBUFFER: u32 = 0x00cd;
const EM_STOPGROUPTYPING: u32 = 0x0458;
const WM_SETFONT: u32 = 0x0030;
const WM_SETICON: u32 = 0x0080;
const APP_ICON_RESOURCE: u16 = 1;
const SM_CXSMICON: i32 = 49;
const SM_CYSMICON: i32 = 50;
const ICON_SMALL: usize = 0;
const IMAGE_ICON: u32 = 1;
const RDW_INVALIDATE: u32 = 0x0001;
const RDW_ERASE: u32 = 0x0004;
const RDW_ALLCHILDREN: u32 = 0x0080;
const NEW: u16 = 101;
const OPEN: u16 = 102;
const SAVE: u16 = 103;
const SAVE_AS: u16 = 104;
const EXIT: u16 = 105;
const RUN: u16 = 106;
const PAUSE: u16 = 107;
const STOP: u16 = 108;
const CHECK: u16 = 109;
const RECORD: u16 = 110;
const RECORD_MOVE: u16 = 111;
const WINDOWS: u16 = 112;
const COORDS: u16 = 113;
const SEARCH: u16 = 114;
const CLEAR: u16 = 115;
const LOG_SAVE: u16 = 116;
const TOP: u16 = 117;
const GEOMETRY: u16 = 118;
const TEMPLATES: u16 = 120;
const FIND_NEXT: u16 = 119;
const FLOW: u16 = 125;
const UNDO: u16 = 127;
const SOURCE: u16 = 130;
const RUN_OPTIONS: u16 = 141;
const INTERFACE_LANGUAGE: u16 = 144;
const MINIMIZE_TO_TRAY: u16 = 143;
const MODULES: u16 = 145;
const GO_TO_ERROR: u16 = 146;
const STEP: u16 = 147;
const VARIABLES: u16 = 148;
const FIRST_RECENT: u16 = 150;
const LAST_RECENT: u16 = FIRST_RECENT + RECENT_LIMIT as u16 - 1;
const MF_GRAYED: u32 = 0x0001;
const MF_CHECKED: u32 = 0x0008;
const MF_POPUP: u32 = 0x0010;
const MF_BYPOSITION: u32 = 0x0400;
const TICK: usize = 1;
const MODULE_DOWNLOAD_TICK: usize = 3;
const RECOVERY_TICK: usize = 4;
const WM_CLOSE: u32 = 0x0010;
const WM_SYSCOMMAND: u32 = 0x0112;
const SC_MINIMIZE: usize = 0xf020;
const FINISH_EXIT: u32 = 0x8002;
const SHOW_VARIABLES: u32 = 0x8003;
const GLOBAL_HOTKEYS: [(u16, u32, &str); 4] = [
    (STOP, 0x77, "Ctrl+Alt+F8"),
    (RUN, 0x78, "Ctrl+Alt+F9"),
    (PAUSE, 0x79, "Ctrl+Alt+F10"),
    (RECORD, 0x7a, "Ctrl+Alt+F11"),
];
const TPM_NONOTIFY: u32 = 0x0080;
const TPM_RETURNCMD: u32 = 0x0100;

#[link(name = "user32")]
unsafe extern "system" {
    fn AllowSetForegroundWindow(pid: u32) -> i32;
    fn GetCursorInfo(info: *mut CursorInfo) -> i32;
    fn CheckMenuItem(menu: Handle, id: u32, flags: u32) -> u32;
    fn EnableMenuItem(menu: Handle, id: u32, flags: u32) -> i32;
    fn GetMenu(hwnd: Handle) -> Handle;
    fn GetDlgItem(hwnd: Handle, id: i32) -> Handle;
    fn DrawMenuBar(hwnd: Handle) -> i32;
    fn InsertMenuW(menu: Handle, item: u32, flags: u32, id: usize, label: *const u16) -> i32;
    fn GetMenuItemCount(menu: Handle) -> i32;
    fn DeleteMenu(menu: Handle, item: u32, flags: u32) -> i32;
    fn DestroyMenu(menu: Handle) -> i32;
    fn TrackPopupMenu(
        menu: Handle,
        flags: u32,
        x: i32,
        y: i32,
        reserved: i32,
        owner: Handle,
        exclude: *const Rect,
    ) -> u32;
    fn MessageBeep(kind: u32) -> i32;
    fn AdjustWindowRectExForDpi(rect: *mut Rect, style: u32, menu: i32, ex: u32, dpi: u32) -> i32;
    fn IsChild(parent: Handle, window: Handle) -> i32;
    fn IsWindowEnabled(window: Handle) -> i32;
    fn MonitorFromWindow(window: Handle, flags: u32) -> Handle;
    fn MonitorFromPoint(point: win::Point, flags: u32) -> Handle;
    fn GetMonitorInfoW(monitor: Handle, info: *mut MonitorInfo) -> i32;
    fn RedrawWindow(hwnd: Handle, rect: *const Rect, region: Handle, flags: u32) -> i32;
}
#[repr(C)]
#[derive(Default)]
struct CursorInfo {
    size: u32,
    flags: u32,
    handle: Handle,
    position: win::Point,
}
pub fn cursor_kind() -> Handle {
    let mut c = CursorInfo {
        size: std::mem::size_of::<CursorInfo>() as u32,
        ..CursorInfo::default()
    };
    unsafe {
        GetCursorInfo(&mut c);
    }
    (32512..=32651)
        .find(|id| unsafe { win::LoadCursorW(0, *id as *const u16) } == c.handle)
        .unwrap_or(0)
}
#[repr(C)]
struct Version {
    size: u32,
    major: u32,
    minor: u32,
    build: u32,
    platform: u32,
    csd: [u16; 128],
}
#[link(name = "ntdll")]
unsafe extern "system" {
    fn RtlGetVersion(info: *mut Version) -> i32;
}
pub fn windows_version() -> String {
    let mut v = Version {
        size: std::mem::size_of::<Version>() as u32,
        major: 0,
        minor: 0,
        build: 0,
        platform: 0,
        csd: [0; 128],
    };
    unsafe {
        RtlGetVersion(&mut v);
    }
    format!("{}.{}.{}", v.major, v.minor, v.build)
}
fn module() -> Handle {
    unsafe { win::GetModuleHandleW(ptr::null()) }
}
fn send(h: Handle, m: u32, w: usize, l: isize) -> isize {
    unsafe { win::SendMessageW(h, m, w, l) }
}
fn set_text(h: Handle, text: &str) {
    unsafe {
        win::SetWindowTextW(h, win::wide(text).as_ptr());
    }
}
fn edit_text(h: Handle, maximum: usize) -> Result<String> {
    let len = unsafe { win::GetWindowTextLengthW(h) }.max(0) as usize;
    if len > maximum {
        return Err(text::TEXT_TOO_LARGE.get().into());
    }
    let mut buf = vec![0u16; len + 1];
    let count =
        unsafe { win::GetWindowTextW(h, buf.as_mut_ptr(), buf.len() as i32) }.max(0) as usize;
    Ok(String::from_utf16_lossy(&buf[..count]))
}
fn font(h: Handle, fixed: bool) {
    let n = if fixed { 16 } else { 17 };
    send(h, WM_SETFONT, unsafe { win::GetStockObject(n) } as usize, 1);
}
fn create(parent: Handle, class: &str, text: &str, style: u32, id: u16) -> Result<Handle> {
    let h = unsafe {
        win::CreateWindowExW(
            0,
            win::wide(class).as_ptr(),
            win::wide(text).as_ptr(),
            style,
            0,
            0,
            100,
            24,
            parent,
            id as Handle,
            module(),
            ptr::null_mut(),
        )
    };
    win::require(h != 0, class)?;
    Ok(h)
}
fn child(parent: Handle, class: &str, text: &str, style: u32, id: u16) -> Result<Handle> {
    let h = create(parent, class, text, WS_CHILD | WS_VISIBLE | style, id)?;
    font(h, false);
    Ok(h)
}
fn position(h: Handle, x: i32, y: i32, w: i32, height: i32) {
    unsafe {
        win::MoveWindow(h, x, y, w.max(0), height.max(0), 1);
    }
}
fn register(name: &str, procedure: win::WndProc, color: Handle, style: u32) -> Result<()> {
    let w = win::wide(name);
    let wc = win::WndClass {
        style,
        procedure,
        class_extra: 0,
        window_extra: 0,
        module: module(),
        icon: unsafe { win::LoadIconW(module(), APP_ICON_RESOURCE as *const u16) },
        cursor: unsafe { win::LoadCursorW(0, 32512 as *const u16) },
        background: color,
        menu: ptr::null(),
        name: w.as_ptr(),
    };
    let atom = unsafe { win::RegisterClassW(&wc) };
    if atom != 0 || std::io::Error::last_os_error().raw_os_error() == Some(1410) {
        Ok(())
    } else {
        win::require(false, "RegisterClassW")
    }
}
#[repr(C)]
struct MonitorInfo {
    size: u32,
    bounds: Rect,
    work: Rect,
    flags: u32,
}

fn monitor_info(owner: Handle) -> Option<MonitorInfo> {
    let mut info = MonitorInfo {
        size: std::mem::size_of::<MonitorInfo>() as u32,
        bounds: Rect::default(),
        work: Rect::default(),
        flags: 0,
    };
    unsafe {
        let monitor = if owner != 0 {
            MonitorFromWindow(owner, 2)
        } else {
            MonitorFromPoint(win::Point::default(), 1)
        };
        if monitor != 0 && GetMonitorInfoW(monitor, &mut info) != 0 {
            return Some(info);
        }
    }
    None
}

fn work_area(owner: Handle) -> Rect {
    monitor_info(owner).map_or_else(win::desktop_area, |monitor| monitor.work)
}

fn top_window(
    class: &str,
    title: &str,
    owner: Handle,
    w: i32,
    h: i32,
    style: u32,
) -> Result<Handle> {
    let area = work_area(owner);
    let x = area.left + (area.width() - w) / 2;
    let y = area.top + (area.height() - h) / 2;
    let hwnd = unsafe {
        win::CreateWindowExW(
            0,
            win::wide(class).as_ptr(),
            win::wide(title).as_ptr(),
            style,
            x,
            y,
            w,
            h,
            owner,
            0,
            module(),
            ptr::null_mut(),
        )
    };
    win::require(hwnd != 0, class)?;
    // Keep the small icon for the lifetime of the process and bypass the shared icon cache.
    static SMALL_ICON: OnceLock<Handle> = OnceLock::new();
    let small_icon = *SMALL_ICON.get_or_init(|| unsafe {
        win::LoadImageW(
            module(),
            APP_ICON_RESOURCE as *const u16,
            IMAGE_ICON,
            win::GetSystemMetrics(SM_CXSMICON),
            win::GetSystemMetrics(SM_CYSMICON),
            0,
        )
    });
    if small_icon != 0 {
        send(hwnd, WM_SETICON, ICON_SMALL, small_icon);
    }
    Ok(hwnd)
}
pub(crate) fn error(h: Handle, msg: &str) {
    notice(h, "CmsDesk", msg, 0x10);
}
fn notice(owner: Handle, title: &str, message: &str, icon: u32) {
    let actions = [(1, text::OK.get())];
    unsafe { MessageBeep(icon) };
    if dialog(owner, title, message, Input::Notice(&actions), 0, None).is_err() {
        win::box_message(owner, message, title, icon);
    }
}
fn file_dialog(owner: Handle, save: bool, current: Option<&Path>) -> Result<Option<PathBuf>> {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt};
    let mut buf = vec![0u16; 32768];
    if let Some(name) = current.and_then(Path::file_name) {
        use std::os::windows::ffi::OsStrExt;
        for (place, c) in buf.iter_mut().take(32767).zip(name.encode_wide()) {
            *place = c;
        }
    }
    let filter = win::wide(&format!(
        "{} (*.cms)\0*.cms\0{} (*.txt)\0*.txt\0{}\0*.*\0",
        text::CMS_FILES.get(),
        text::TEXT_FILES.get(),
        text::ALL_FILES.get()
    ));
    let text_file = current
        .and_then(Path::extension)
        .is_some_and(|ext| ext == "txt");
    let ext = win::wide(if text_file { "txt" } else { "cms" });
    let mut d = win::FileDialog {
        size: std::mem::size_of::<win::FileDialog>() as u32,
        owner,
        filter: filter.as_ptr(),
        index: if text_file { 2 } else { 1 },
        file: buf.as_mut_ptr(),
        max_file: buf.len() as u32,
        default_ext: ext.as_ptr(),
        flags: 0x80000 | 0x800 | 0x8 | if save { 2 } else { 0x1000 },
        ..win::FileDialog::default()
    };
    let ok = unsafe {
        if save {
            win::GetSaveFileNameW(&mut d)
        } else {
            win::GetOpenFileNameW(&mut d)
        }
    };
    if ok == 0 {
        let code = unsafe { win::CommDlgExtendedError() };
        if code != 0 {
            return Err(format!("{} ({code:#x})", text::FILE_DIALOG.get()));
        }
        return Ok(None);
    }
    let end = buf.iter().position(|&v| v == 0).unwrap_or(buf.len());
    Ok(Some(PathBuf::from(OsString::from_wide(&buf[..end]))))
}

struct Job {
    child: Child,
    stdin: Option<ChildStdin>,
    request: Receiver<std::io::Result<ChildStdin>>,
    output: Receiver<String>,
    overflow: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    paused: bool,
    pause_confirmed: bool,
    variables: String,
    deadline: Option<Instant>,
    stop_sent: bool,
    locale: Locale,
    error: bool,
    path: PathBuf,
    untitled: bool,
}
impl Job {
    fn new(request: Request, untitled: bool) -> Result<Self> {
        let path = request.path.clone();
        let paused = request.step;
        let locale = localization::current();
        let mut child = Command::new(std::env::current_exe().map_err(|e| e.to_string())?)
            .arg("--worker")
            .arg(locale.code())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .creation_flags(0x08000000)
            .spawn()
            .map_err(|e| e.to_string())?;
        unsafe {
            AllowSetForegroundWindow(child.id());
        }
        let mut input = child.stdin.take().unwrap();
        let out = child.stdout.take().unwrap();
        let (ready, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            let result = request.send(&mut input).map(|_| input);
            let _ = ready.send(result);
        });
        let (tx, rx) = mpsc::sync_channel(512);
        let overflow = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let dropped = overflow.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(out).lines() {
                let Ok(line) = line else {
                    break;
                };
                if line.starts_with("log\t") || line.starts_with("hint\t") {
                    match tx.try_send(line) {
                        Ok(()) => {}
                        Err(mpsc::TrySendError::Full(_)) => {
                            dropped.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        }
                        Err(mpsc::TrySendError::Disconnected(_)) => break,
                    }
                } else if tx.send(line).is_err() {
                    break;
                }
            }
        });
        Ok(Self {
            child,
            stdin: None,
            request: receiver,
            output: rx,
            overflow,
            paused,
            pause_confirmed: false,
            variables: String::new(),
            deadline: None,
            stop_sent: false,
            locale,
            error: false,
            path,
            untitled,
        })
    }
    fn command(&mut self, line: &[u8]) {
        if let Some(w) = &mut self.stdin {
            let _ = w.write_all(line);
        }
    }
    fn sync_locale(&mut self) {
        let locale = localization::current();
        if self.locale != locale && self.stdin.is_some() {
            self.command(format!("locale {}\n", locale.code()).as_bytes());
            self.locale = locale;
        }
    }
    fn stop(&mut self) {
        if self.deadline.is_none() {
            self.deadline = Some(Instant::now() + Duration::from_millis(1500));
        }
        self.send_stop();
    }
    fn send_stop(&mut self) {
        if self.stdin.is_some() && !self.stop_sent {
            self.command(b"stop\n");
            self.stop_sent = true;
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct RunOptions {
    repeats: u32,
    delay: u32,
    interval: u32,
}

impl Default for RunOptions {
    fn default() -> Self {
        Self {
            repeats: 1,
            delay: 0,
            interval: 0,
        }
    }
}

impl RunOptions {
    fn repeats(self) -> bool {
        self.repeats != 1
    }

    fn effective_interval(self) -> u32 {
        if self.repeats() { self.interval } else { 0 }
    }

    fn is_custom(self) -> bool {
        self.repeats() || self.delay != 0
    }
}

const SET_RUN_COUNT: usize = 1;
const TOGGLE_UNTIL_STOPPED: usize = 2;
const SET_RUN_DELAY: usize = 3;
const SET_RUN_INTERVAL: usize = 4;

struct LogLine {
    text: String,
    error: Option<ErrorLocation>,
}

#[derive(Clone)]
struct ErrorLocation {
    path: Option<PathBuf>,
    document: Option<u64>,
    line: usize,
}

fn diagnostic_location(message: &str) -> Option<(&Path, usize)> {
    let (location, _) = message.split_once("): ")?;
    let (path, line) = location.rsplit_once('(')?;
    let path = Path::new(path);
    let line = line.parse().ok()?;
    (path.is_absolute() && line > 0).then_some((path, line))
}

struct Editor {
    hwnd: Handle,
    tabs: remote::tabs::Tabs,
    source: Handle,
    log: Handle,
    status: Handle,
    status_translation: RefCell<Option<(Translation, Option<String>)>>,
    view: View,
    flow: editor_flow::View,
    flow_button: Handle,
    toolbar: Vec<(Handle, i32)>,
    run: Handle,
    run_options_button: Handle,
    run_options: RunOptions,
    check: Handle,
    pause: Handle,
    stop: Handle,
    record: Handle,
    path: Option<PathBuf>,
    document: u64,
    recent_menu: Handle,
    debug_menu: Handle,
    recent: RecentFiles,
    recovery: Option<recovery::Recovery>,
    recovery_active: Cell<bool>,
    language_preference: Option<PathBuf>,
    tray: Tray,
    title: String,
    arguments: String,
    saved_source: String,
    dirty: bool,
    opening: bool,
    close_after_stop: bool,
    job: Option<Job>,
    module_download: Option<Receiver<Result<()>>>,
    recording: bool,
    record_move: bool,
    target: (Handle, u32),
    show_log: bool,
    pin: bool,
    lines: VecDeque<LogLine>,
    search: Search,
}
thread_local! {static EDITOR:RefCell<Option<Editor>>=const{RefCell::new(None)};}

impl Editor {
    fn new(hwnd: Handle, arguments: String) -> Result<Self> {
        let mut toolbar = Vec::new();
        let mut button = |label, w, id| -> Result<Handle> {
            let h = editor_view::button(hwnd, label, id)?;
            toolbar.push((h, w));
            Ok(h)
        };
        let run = button(text::RUN.get(), 126, RUN)?;
        let run_options_button = button(text::RUN_OPTIONS.get(), 38, RUN_OPTIONS)?;
        let pause = button(text::PAUSE.get(), 100, PAUSE)?;
        let stop = button(text::STOP.get(), 76, STOP)?;
        let record = button(text::RECORD.get(), 105, RECORD)?;
        let check = button(text::CHECK.get(), 104, CHECK)?;
        let target_button = button(text::DESKTOP.get(), 136, WINDOWS)?;
        let flow_button = button(text::FLOW.get(), 85, FLOW)?;
        let source = child(
            hwnd,
            "RICHEDIT50W",
            "",
            WS_TABSTOP | WS_VSCROLL | WS_HSCROLL | 4 | 0x40 | 0x80 | 0x100 | 0x1000,
            SOURCE,
        )?;
        font(source, true);
        send(source, 0x0435, 0, MAX_SOURCE as isize);
        send(source, 0x0445, 0, 1);
        let log = child(
            hwnd,
            "EDIT",
            "",
            WS_VSCROLL | WS_HSCROLL | 4 | 0x40 | 0x80 | 0x800,
            editor_view::JOURNAL,
        )?;
        font(log, true);
        let status = child(
            hwnd,
            "STATIC",
            &format!("   {}", text::READY.get()),
            0x200 | 0x4000,
            editor_view::STATUS,
        )?;
        let view = View::new(hwnd, source, log, target_button)?;
        let flow = editor_flow::View::new(hwnd)?;
        let settings_dir = localization::settings_dir();
        let tray = Tray::new(
            settings_dir
                .as_ref()
                .map(|dir| dir.join("minimize-to-tray.txt")),
        );
        let mut e = Self {
            hwnd,
            tabs: remote::tabs::Tabs::new(hwnd)?,
            source,
            log,
            status,
            status_translation: RefCell::new(Some((text::READY, None))),
            view,
            flow,
            flow_button,
            toolbar,
            run,
            run_options_button,
            run_options: RunOptions::default(),
            check,
            pause,
            stop,
            record,
            path: None,
            document: 0,
            recent_menu: 0,
            debug_menu: 0,
            recent: RecentFiles::new(settings_dir.map(|dir| dir.join("recent-files.txt"))),
            recovery: None,
            recovery_active: Cell::new(false),
            language_preference: localization::preference_path(),
            tray,
            title: String::new(),
            arguments,
            saved_source: String::new(),
            dirty: false,
            opening: false,
            close_after_stop: false,
            job: None,
            module_download: None,
            recording: false,
            record_move: false,
            target: (0, 0),
            show_log: true,
            pin: false,
            lines: VecDeque::new(),
            search: Search::new(hwnd)?,
        };
        e.rebuild_menu()?;
        e.update_controls();
        e.layout();
        Ok(e)
    }
    fn rebuild_menu(&mut self) -> Result<()> {
        let menu = OwnedMenu::new(false)?;
        let file_menu = menu_group(
            menu.0,
            text::FILE.get(),
            &[
                (text::NEW.get(), NEW),
                (text::OPEN.get(), OPEN),
                (text::SAVE.get(), SAVE),
                (text::SAVE_AS.get(), SAVE_AS),
                (text::EXIT.get(), EXIT),
            ],
        )?;
        let recent = OwnedMenu::new(true)?;
        let inserted = unsafe {
            InsertMenuW(
                file_menu,
                u32::from(SAVE),
                MF_POPUP,
                recent.0 as usize,
                win::wide(text::RECENT.get()).as_ptr(),
            )
        };
        win::require(inserted != 0, "InsertMenuW")?;
        let recent_menu = recent.0;
        std::mem::forget(recent);
        Self::fill_recent_menu(recent_menu, self.recent.paths())?;
        menu_group(
            menu.0,
            text::EDIT.get(),
            &[
                (text::SEARCH.get(), SEARCH),
                (text::FIND_NEXT.get(), FIND_NEXT),
                (text::INSERT_COORDINATES.get(), COORDS),
                (text::INSERT_TEMPLATE.get(), TEMPLATES),
            ],
        )?;
        menu_group(
            menu.0,
            text::WINDOWS.get(),
            &[
                (text::WINDOW_MANAGER.get(), WINDOWS),
                (text::WINDOW_GEOMETRY.get(), GEOMETRY),
                (text::ALWAYS_ON_TOP.get(), TOP),
            ],
        )?;
        menu_group(
            menu.0,
            text::LOG.get(),
            &[
                (text::GO_TO_ERROR.get(), GO_TO_ERROR),
                (text::CLEAR.get(), CLEAR),
                (text::SAVE_LOG.get(), LOG_SAVE),
            ],
        )?;
        let settings_menu = menu_group(
            menu.0,
            text::SETTINGS.get(),
            &[
                (text::INTERFACE_LANGUAGE.get(), INTERFACE_LANGUAGE),
                (text::RECORD_MOVEMENT.get(), RECORD_MOVE),
                (text::MINIMIZE_TO_TRAY.get(), MINIMIZE_TO_TRAY),
                (modules::text::MENU.get(), MODULES),
            ],
        )?;
        for (item, checked) in [
            (MINIMIZE_TO_TRAY, self.tray.enabled),
            (RECORD_MOVE, self.record_move),
        ] {
            unsafe {
                CheckMenuItem(
                    settings_menu,
                    u32::from(item),
                    if checked { MF_CHECKED } else { 0 },
                )
            };
        }
        crate::catalog::add_to(menu.0)?;
        let debug_menu = menu_group(
            menu.0,
            text::DEBUG.get(),
            &[(text::STEP.get(), STEP), (text::VARIABLES.get(), VARIABLES)],
        )?;
        let old = unsafe { GetMenu(self.hwnd) };
        win::require(unsafe { win::SetMenu(self.hwnd, menu.0) } != 0, "SetMenu")?;
        std::mem::forget(menu);
        self.recent_menu = recent_menu;
        self.debug_menu = debug_menu;
        unsafe {
            if old != 0 {
                DestroyMenu(old);
            }
            DrawMenuBar(self.hwnd);
        }
        Ok(())
    }
    fn status(&self, text: &str) {
        self.status_translation.replace(None);
        set_text(self.status, &format!("   {text}"));
    }
    fn status_text(&self, message: Translation) {
        self.status_translation.replace(Some((message, None)));
        self.refresh_status();
    }
    fn status_value(&self, message: Translation, value: impl std::fmt::Display) {
        self.status_translation
            .replace(Some((message, Some(value.to_string()))));
        self.refresh_status();
    }
    fn refresh_status(&self) {
        if let Some((message, value)) = self.status_translation.borrow().as_ref() {
            let message = value.as_ref().map_or_else(
                || std::borrow::Cow::Borrowed(message.get()),
                |value| std::borrow::Cow::Owned(message.with(value)),
            );
            set_text(self.status, &format!("   {message}"));
        }
    }
    fn caption(&self) {
        if self.recovery.is_some() {
            let modified = self.is_modified();
            if self.recovery_active.replace(modified) != modified {
                unsafe {
                    if modified {
                        win::SetTimer(self.hwnd, RECOVERY_TICK, 1500, ptr::null());
                    } else {
                        win::KillTimer(self.hwnd, RECOVERY_TICK);
                    }
                }
            }
        }
        let base = self
            .path
            .as_deref()
            .and_then(Path::file_name)
            .map(|v| v.to_string_lossy())
            .unwrap_or(text::UNTITLED.get().into());
        let name = if self.title.is_empty() {
            base.as_ref()
        } else {
            self.title.as_str()
        };
        set_text(
            self.hwnd,
            &format!(
                "{}{name} — CmsDesk",
                if self.is_modified() { "* " } else { "" }
            ),
        );
        self.view.set_file(base.as_ref(), self.is_modified());
    }
    fn layout(&self) {
        let Ok(r) = win::rect(self.hwnd, true) else {
            return;
        };
        let dpi = unsafe { win::GetDpiForWindow(self.hwnd) }.max(96) as i32;
        let d = |x: i32| x * dpi / 96;
        self.tabs.layout(r.right, r.bottom, d);
        if self.tabs.panel() != 0 {
            return;
        }
        self.view
            .update_fonts(dpi, self.status, &self.toolbar, self.flow.buttons());
        let inset = d(12);
        let gap = d(5);
        let mut x = inset;
        let mut y = d(38);
        let (actions, views) = self.toolbar.split_at(6);
        for group in [actions, views] {
            let width =
                group.iter().map(|(_, w)| d(*w)).sum::<i32>() + gap * (group.len() as i32 - 1);
            if x + width > r.right - inset && x > inset {
                x = inset;
                y += d(39);
            }
            for &(control, width) in group {
                position(control, x, y, d(width), d(30));
                x += d(width) + gap;
            }
            x += d(10) - gap;
        }
        let top = y + d(41);
        let bottom = r.bottom - d(29);
        let room = (bottom - top).max(0);
        let log_h = if self.show_log {
            (room / 5).clamp(d(72), d(142)).min(room / 2)
        } else {
            0
        };
        self.view
            .layout(r.right, top, bottom, log_h, d, self.flow.active);
        self.flow.layout(r.right, top, room - log_h);
        let status_width = if self.flow.active {
            r.right
        } else {
            r.right - d(128)
        };
        position(self.status, 0, bottom + 1, status_width, d(29) - 1);
        // Moving between toolbar rows can expose pixels copied by sibling controls.
        unsafe {
            RedrawWindow(
                self.hwnd,
                ptr::null(),
                0,
                RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN,
            )
        };
    }
    fn set_source(&mut self, path: Option<PathBuf>, text: &str) {
        self.clear_recovery();
        let text = self.flow.reset(text);
        self.show_flow(false);
        self.opening = true;
        set_text(self.source, text);
        send(self.source, EM_EMPTYUNDOBUFFER, 0, 0);
        self.saved_source = edit_text(self.source, MAX_SOURCE).unwrap_or_else(|_| text.into());
        self.path = path;
        self.document += 1;
        self.dirty = false;
        self.title.clear();
        self.opening = false;
        self.caption();
        self.view.refresh();
    }
    fn load(&mut self, path: PathBuf) -> Result<()> {
        let path = std::path::absolute(path).map_err(|e| e.to_string())?;
        let text = language::read_text(&path)?;
        self.recent.record(&path);
        self.set_source(Some(path), &text);
        self.populate_recent_menu()?;
        Ok(())
    }
    fn populate_recent_menu(&self) -> Result<()> {
        let menu = self.recent_menu;
        let count = unsafe { GetMenuItemCount(menu) };
        win::require(count >= 0, "GetMenuItemCount")?;
        for position in (0..count as u32).rev() {
            win::require(
                unsafe { DeleteMenu(menu, position, MF_BYPOSITION) } != 0,
                "DeleteMenu",
            )?;
        }
        Self::fill_recent_menu(menu, self.recent.paths())
    }
    fn fill_recent_menu(menu: Handle, paths: &[PathBuf]) -> Result<()> {
        if paths.is_empty() {
            let label = win::wide(text::NO_RECENT.get());
            return win::require(
                unsafe { win::AppendMenuW(menu, MF_GRAYED, 0, label.as_ptr()) } != 0,
                "AppendMenuW",
            );
        }
        for (id, path) in (FIRST_RECENT..=LAST_RECENT).zip(paths) {
            let label = win::wide(&path.to_string_lossy().replace('&', "&&"));
            win::require(
                unsafe { win::AppendMenuW(menu, 0, usize::from(id), label.as_ptr()) } != 0,
                "AppendMenuW",
            )?;
        }
        Ok(())
    }
    fn save(&mut self, as_copy: bool) -> Result<bool> {
        self.sync_flow()?;
        let path = if as_copy || self.path.is_none() {
            file_dialog(self.hwnd, true, self.path.as_deref())?
        } else {
            self.path.clone()
        };
        let Some(path) = path else {
            return Ok(false);
        };
        let source = edit_text(self.source, MAX_SOURCE)?;
        let text = self.flow.source_for_save(source.clone())?;
        win::save_file(&path, text.as_bytes())?;
        self.path = Some(path);
        self.saved_source = source;
        self.dirty = false;
        self.flow.mark_saved();
        self.clear_recovery();
        self.caption();
        self.status_text(text::SCRIPT_SAVED);
        Ok(true)
    }
    fn save_recovery(&mut self) {
        if !self.is_modified() {
            self.clear_recovery();
            return;
        }
        if let Some(recovery) = &mut self.recovery {
            let result = edit_text(self.source, MAX_SOURCE).and_then(|source| {
                let source = self.flow.source_for_save(source)?;
                recovery.write(self.path.as_deref(), &source)
            });
            if let Err(message) = result {
                self.status_value(text::DRAFT_ERROR, message);
            }
        }
    }

    fn clear_recovery(&mut self) {
        if let Some(recovery) = &mut self.recovery
            && let Err(message) = recovery.clear()
        {
            self.status_value(text::DRAFT_ERROR, message);
        }
    }

    fn start_recovery(&mut self, offer: bool) -> Result<()> {
        let Some(dir) = localization::settings_dir() else {
            return Ok(());
        };
        let dir = dir.join("recovery");
        let (mut slot, draft) = recovery::Recovery::open(&dir, offer)?;
        if let Some(draft) = draft {
            let actions = [
                (6, text::YES.get()),
                (7, text::NO.get()),
                (2, text::CANCEL.get()),
            ];
            let name = draft
                .path
                .as_deref()
                .map_or_else(|| text::UNTITLED.get().into(), Path::to_string_lossy);
            match dialog(
                self.hwnd,
                "CmsDesk",
                &text::RECOVER_DRAFT.with(name),
                Input::Notice(&actions),
                0,
                None,
            )?
            .as_deref()
            {
                Some("6") => {
                    self.set_source(draft.path, &draft.source);
                    self.dirty = true;
                }
                Some("7") => slot.clear()?,
                _ => {
                    slot = recovery::Recovery::open(&dir, false)?.0;
                }
            }
        }
        self.recovery = Some(slot);
        Ok(())
    }
    fn sync_flow(&mut self) -> Result<()> {
        if self.flow.dirty {
            let text = self.flow.source()?;
            self.apply_flow(text)?;
        }
        Ok(())
    }
    fn apply_flow(&mut self, text: String) -> Result<()> {
        let previous = edit_text(self.source, MAX_SOURCE)?;
        if previous.lines().ne(text.lines()) {
            self.replace_source(&text);
            self.dirty = true;
        }
        let path = self
            .path
            .as_deref()
            .unwrap_or_else(|| Path::new("script.cms"));
        self.flow.synced(edit_text(self.source, MAX_SOURCE)?, path);
        self.caption();
        Ok(())
    }
    fn replace_source(&mut self, text: &str) {
        let wide = win::wide(text);
        self.opening = true;
        send(self.source, EM_STOPGROUPTYPING, 0, 0);
        send(self.source, EM_SETSEL, 0, -1);
        send(self.source, EM_REPLACESEL, 1, wide.as_ptr() as isize);
        send(self.source, EM_SETSEL, 0, 0);
        self.opening = false;
    }
    fn undo(&mut self) -> Result<()> {
        if self.flow.active {
            if let Some(source) = self.flow.undo() {
                // A synchronized graph edit has a matching Rich Edit undo entry.
                send(self.source, EM_UNDO, 0, 0);
                if edit_text(self.source, MAX_SOURCE)? != source.as_ref() {
                    self.replace_source(&source);
                }
                self.dirty = edit_text(self.source, MAX_SOURCE)? != self.saved_source;
            }
        } else {
            if send(self.source, EM_UNDO, 0, 0) == 0 {
                return Ok(());
            }
            self.dirty = edit_text(self.source, MAX_SOURCE)? != self.saved_source;
            self.view.schedule_refresh();
        }
        if !self.is_modified() {
            self.clear_recovery();
        }
        self.caption();
        Ok(())
    }
    fn toggle_flow(&mut self) -> Result<()> {
        if self.flow.active {
            self.sync_flow()?;
        } else {
            let path = self
                .path
                .as_deref()
                .unwrap_or_else(|| Path::new("script.cms"));
            self.flow.load(edit_text(self.source, MAX_SOURCE)?, path)?;
        }
        self.show_flow(!self.flow.active);
        if !self.flow.active {
            self.view.refresh();
        }
        Ok(())
    }
    fn show_flow(&mut self, active: bool) {
        self.flow.active = active;
        set_text(
            self.flow_button,
            if active {
                text::CODE.get()
            } else {
                text::FLOW.get()
            },
        );
        self.layout();
        self.update_controls();
        if active {
            unsafe { win::KillTimer(self.hwnd, REFRESH) };
            self.flow.focus();
        } else {
            unsafe { win::SetFocus(self.source) };
        }
    }
    fn allow_replace(&mut self) -> Result<bool> {
        if self.job.is_some() || self.recording {
            return Ok(false);
        }
        if !self.is_modified() {
            return Ok(true);
        }
        let actions = [
            (6, text::YES.get()),
            (7, text::NO.get()),
            (2, text::CANCEL.get()),
        ];
        unsafe { MessageBeep(0x20) };
        match dialog(
            self.hwnd,
            "CmsDesk",
            text::SAVE_CHANGES.get(),
            Input::Notice(&actions),
            0,
            None,
        )?
        .as_deref()
        {
            Some("6") => self.save(false),
            Some("7") => Ok(true),
            _ => Ok(false),
        }
    }
    fn is_modified(&self) -> bool {
        self.dirty || self.flow.is_modified()
    }
    fn update_controls(&self) {
        let idle = self.job.is_none() && !self.recording;
        self.flow.update_actions(idle);
        let paused = self
            .job
            .as_ref()
            .is_some_and(|job| job.pause_confirmed && job.deadline.is_none());
        unsafe {
            for (id, enabled) in [(STEP, idle || paused), (VARIABLES, paused)] {
                EnableMenuItem(
                    self.debug_menu,
                    u32::from(id),
                    if enabled { 0 } else { MF_GRAYED },
                );
            }
            win::EnableWindow(self.run, i32::from(idle));
            win::EnableWindow(self.run_options_button, i32::from(idle));
            win::EnableWindow(self.check, i32::from(idle));
            win::EnableWindow(self.stop, i32::from(!idle));
            win::EnableWindow(
                self.pause,
                i32::from(
                    self.job
                        .as_ref()
                        .is_some_and(|j| j.stdin.is_some() && j.deadline.is_none()),
                ),
            );
            win::EnableWindow(
                self.record,
                i32::from(self.job.is_none() && !self.flow.active),
            );
            win::EnableWindow(self.flow_button, i32::from(idle));
        }
        set_text(
            self.pause,
            if self.job.as_ref().is_some_and(|j| j.paused) {
                text::RESUME.get()
            } else {
                text::PAUSE.get()
            },
        );
        set_text(
            self.record,
            if self.recording {
                text::FINISH.get()
            } else {
                text::RECORD.get()
            },
        );
        send(self.source, EM_SETREADONLY, usize::from(!idle), 0);
    }

    fn show_run_options(&mut self) -> Result<()> {
        if self.job.is_some() || self.recording {
            return Ok(());
        }
        let options = &mut self.run_options;
        let anchor = win::rect(self.run_options_button, false)?;
        let count = format!("{}…", text::REPEATS.get());
        let count = if options.repeats == 0 {
            count
        } else {
            format!("{count}\t{}", options.repeats)
        };
        let delay = format!("{}…\t{}", text::DELAY.get(), options.delay);
        let interval = format!("{}…\t{}", text::INTERVAL.get(), options.interval);
        let menu = unsafe { win::CreatePopupMenu() };
        win::require(menu != 0, "CreatePopupMenu")?;
        let selected = (|| -> Result<usize> {
            let mut items = vec![
                (SET_RUN_COUNT, count.as_str(), 0),
                (
                    TOGGLE_UNTIL_STOPPED,
                    text::RUN_UNTIL_STOPPED.get(),
                    if options.repeats == 0 { MF_CHECKED } else { 0 },
                ),
                (SET_RUN_DELAY, delay.as_str(), 0),
            ];
            if options.repeats() {
                items.push((SET_RUN_INTERVAL, interval.as_str(), 0));
            }
            for (id, label, flags) in items {
                win::require(
                    unsafe { win::AppendMenuW(menu, flags, id, win::wide(label).as_ptr()) } != 0,
                    "AppendMenuW",
                )?;
            }
            Ok(unsafe {
                TrackPopupMenu(
                    menu,
                    TPM_NONOTIFY | TPM_RETURNCMD,
                    anchor.left,
                    anchor.bottom,
                    0,
                    self.hwnd,
                    ptr::null(),
                )
            } as usize)
        })();
        unsafe { DestroyMenu(menu) };
        let (value, label, min, max) = match selected? {
            TOGGLE_UNTIL_STOPPED => {
                options.repeats = if options.repeats == 0 { 1 } else { 0 };
                self.update_run_options_button();
                return Ok(());
            }
            SET_RUN_COUNT => (&mut options.repeats, text::REPEATS.get(), 1, 999999),
            SET_RUN_DELAY => (&mut options.delay, text::DELAY.get(), 0, 86400),
            SET_RUN_INTERVAL => (&mut options.interval, text::INTERVAL.get(), 0, 86400),
            _ => return Ok(()),
        };
        let prompt = format!("{label} ({min}–{max})");
        let mut draft = (*value).max(min).to_string();
        while let Some(input) = dialog(
            self.hwnd,
            text::RUN_OPTIONS.get(),
            &prompt,
            Input::Text(&draft),
            0,
            None,
        )? {
            if let Ok(number) = input.trim().parse::<u32>()
                && (min..=max).contains(&number)
            {
                *value = number;
                break;
            }
            notice(
                self.hwnd,
                label,
                &text::RUN_VALUE_RANGE.with(format!("{min}–{max}")),
                0x30,
            );
            draft = input;
        }
        self.update_run_options_button();
        Ok(())
    }

    fn update_run_options_button(&self) {
        set_text(
            self.run_options_button,
            if self.run_options.is_custom() {
                text::CUSTOM_RUN_OPTIONS.get()
            } else {
                text::RUN_OPTIONS.get()
            },
        );
        unsafe {
            RedrawWindow(self.run_options_button, ptr::null(), 0, RDW_INVALIDATE);
        }
    }

    fn start_job(&mut self, check: bool, autorun: bool, step: bool) -> Result<()> {
        if self.job.is_some() || self.recording {
            return Ok(());
        }
        self.sync_flow()?;
        let source = edit_text(self.source, MAX_SOURCE)?;
        if source.len() > MAX_SOURCE {
            return Err(text::SCRIPT_TOO_LARGE.get().into());
        }
        let (target, pid) = self.target;
        let options = self.run_options;
        let path = match &self.path {
            Some(p) => p.clone(),
            None => std::env::current_dir()
                .map_err(|e| e.to_string())?
                .join("script.cms"),
        };
        self.job = Some(Job::new(
            Request {
                source,
                path,
                arguments: self.arguments.clone(),
                owner: self.hwnd,
                target,
                pid,
                repeats: options.repeats,
                delay: options.delay * 1000,
                interval: options.effective_interval() * 1000,
                check,
                autorun,
                step,
            },
            self.path.is_none(),
        )?);
        crate::messages::set_active(!check);
        self.update_controls();
        self.status_text(if check {
            text::CHECKING
        } else {
            text::STARTING
        });
        unsafe {
            win::SetTimer(self.hwnd, TICK, 35, ptr::null());
        }
        Ok(())
    }
    fn finish_recording(&mut self) {
        let text = recorder::finish();
        self.recording = false;
        self.update_controls();
        if !text.is_empty() {
            send(self.source, EM_SETSEL, usize::MAX, 0);
            let end = unsafe { win::GetWindowTextLengthW(self.source) } as usize;
            send(self.source, EM_SETSEL, end, end as isize);
            send(
                self.source,
                EM_REPLACESEL,
                1,
                win::wide(&format!("\r\n{text}")).as_ptr() as isize,
            );
            self.dirty = true;
            self.caption();
            self.view.refresh();
        }
        self.status_text(text::RECORDING_FINISHED);
        unsafe {
            win::KillTimer(self.hwnd, TICK);
        }
    }
    fn refresh_log(&self) {
        let text = self
            .lines
            .iter()
            .map(|line| line.text.as_str())
            .collect::<Vec<_>>()
            .join("\r\n");
        set_text(self.log, &text);
        send(self.log, EM_SETSEL, usize::MAX, 0);
        send(self.log, 0x00b7, 0, 0);
    }
    fn append_log(&mut self, line: String) {
        self.push_log(LogLine {
            text: line,
            error: None,
        });
    }

    fn push_log(&mut self, line: LogLine) {
        self.lines.push_back(line);
        while self.lines.len() > 400 {
            self.lines.pop_front();
        }
    }

    fn go_to_error(&mut self) -> Result<()> {
        let location = self
            .lines
            .iter()
            .rev()
            .filter_map(|line| line.error.as_ref())
            .find(|location| location.document == Some(self.document) || location.path.is_some())
            .cloned();
        let Some(location) = location else {
            self.status_text(text::NO_ERROR_LOCATION);
            return Ok(());
        };
        if location.document != Some(self.document) && location.path != self.path {
            if !self.allow_replace()? {
                return Ok(());
            }
            self.load(location.path.unwrap())?;
        }
        if self.flow.active {
            self.sync_flow()?;
            self.show_flow(false);
        }
        if self.view.jump_to_line(location.line) {
            unsafe { win::SetFocus(self.source) };
        } else {
            self.status_text(text::NO_ERROR_LOCATION);
        }
        Ok(())
    }

    fn tick(&mut self) {
        if self.recording && recorder::full() {
            self.finish_recording();
            self.status_text(text::RECORDING_LIMIT);
        }
        let Some(mut job) = self.job.take() else {
            return;
        };
        let mut ready = false;
        if job.stdin.is_none() {
            match job.request.try_recv() {
                Ok(Ok(w)) => {
                    job.stdin = Some(w);
                    job.sync_locale();
                    ready = true;
                }
                Ok(Err(e)) => {
                    self.status(&e.to_string());
                    job.error = true;
                }
                _ => {}
            }
        }
        if job.deadline.is_some() {
            job.send_stop();
        }
        if job.deadline.is_some_and(|d| d <= Instant::now()) {
            let _ = job.child.kill();
            job.deadline = None;
            self.status_text(text::WORKER_TERMINATED);
            job.error = true;
        }
        let mut changed = false;
        let mut show_code = false;
        let mut pause_changed = false;
        let omitted = job.overflow.swap(0, std::sync::atomic::Ordering::Relaxed);
        if omitted > 0 {
            self.append_log(text::LOG_OVERFLOW.with(omitted));
            changed = true;
        }
        let mut disconnected = false;
        for _ in 0..768 {
            let line = match job.output.try_recv() {
                Ok(line) => line,
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    disconnected = true;
                    break;
                }
            };
            if let Some((kind, value)) = line.split_once('\t') {
                match kind {
                    "log" => {
                        self.append_log(value.replace('\u{2028}', "\r\n"));
                        changed = true;
                    }
                    "clear" => {
                        self.lines.clear();
                        changed = true;
                    }
                    "error" => {
                        self.status(value);
                        let error = diagnostic_location(value).map(|(path, line)| {
                            let root = path == job.path;
                            ErrorLocation {
                                path: (!(root && job.untitled)).then(|| path.to_owned()),
                                document: root.then_some(self.document),
                                line,
                            }
                        });
                        self.push_log(LogLine {
                            text: value.into(),
                            error,
                        });
                        changed = true;
                        job.error = true;
                    }
                    "title" => {
                        self.title = value.into();
                        self.caption();
                    }
                    "show" => {
                        self.show_log = value == "1";
                        self.layout();
                    }
                    "state" => {
                        let message = match value {
                            "opened" => text::SCRIPT_OPENED,
                            "running" if job.deadline.is_some() || job.paused => continue,
                            "running" => text::RUNNING,
                            "stopped" => text::STOPPED,
                            "completed" => text::RUN_COMPLETED,
                            _ => continue,
                        };
                        self.status_text(message);
                    }
                    "variables" if job.paused && job.deadline.is_none() => {
                        job.variables = value.replace('\u{2028}', "\r\n");
                    }
                    "variables" => {}
                    "paused" if job.paused && job.deadline.is_none() => {
                        job.pause_confirmed = true;
                        pause_changed = true;
                        if let Some((line, path)) = value.split_once('\t')
                            && let Ok(line) = line.parse::<usize>()
                        {
                            if Path::new(path) == job.path {
                                show_code = self.flow.active && self.tabs.panel() == 0;
                                self.view.mark_paused_line(Some(line));
                            }
                            self.status_value(text::PAUSED_AT, format_args!("{path}({line})"));
                        } else {
                            self.status_text(text::PAUSED);
                        }
                    }
                    "paused" => {}
                    "checked" => self.status_value(text::SYNTAX_CHECKED, value),
                    "hint" => {
                        self.status(&value.replace('\u{2028}', "  "));
                        unsafe {
                            MessageBeep(0);
                        }
                    }
                    "close" => {
                        self.close_after_stop = true;
                    }
                    "steps" => {}
                    _ => self.status(value),
                }
            }
        }
        if changed {
            self.refresh_log();
        }
        if disconnected && let Ok(Some(exit)) = job.child.try_wait() {
            self.view.mark_paused_line(None);
            crate::messages::set_active(false);
            if !exit.success() && !job.error {
                self.status_value(text::WORKER_EXIT, exit);
            }
            unsafe {
                win::KillTimer(self.hwnd, TICK);
            }
            self.update_controls();
            if std::mem::take(&mut self.close_after_stop) {
                unsafe {
                    win::PostMessageW(self.hwnd, FINISH_EXIT, 0, 0);
                }
            }
            return;
        }
        self.job = Some(job);
        if show_code {
            self.show_flow(false);
        }
        if ready || pause_changed {
            self.update_controls();
        }
    }
    fn show_modules(&mut self) -> Result<()> {
        use modules::{Status, text};
        if self.module_download.is_some() {
            self.status_text(text::DOWNLOADING);
            return Ok(());
        }
        let summary = match modules::status() {
            Status::Missing => text::NOT_INSTALLED,
            Status::Installed => text::INSTALLED,
            Status::Invalid => text::INVALID,
        };
        let url = modules::download_url();
        let mut choices = vec![text::PICK.get().to_owned()];
        let prompt = if url.is_some() {
            choices.insert(0, text::DOWNLOAD.get().to_owned());
            summary.get().to_owned()
        } else {
            format!("{}\r\n{}", summary.get(), text::NO_RELEASE.get())
        };
        let Some(selection) = dialog(
            self.hwnd,
            text::TITLE.get(),
            &prompt,
            Input::Choices(&choices, 0),
            0,
            None,
        )?
        else {
            return Ok(());
        };
        if let Some(url) = url.filter(|_| selection == "0") {
            let (sender, receiver) = mpsc::channel();
            win::require(
                unsafe { win::SetTimer(self.hwnd, MODULE_DOWNLOAD_TICK, 100, ptr::null()) } != 0,
                "SetTimer",
            )?;
            self.module_download = Some(receiver);
            self.status_text(text::DOWNLOADING);
            std::thread::spawn(move || {
                let _ = sender.send(modules::download(&url));
            });
        } else if let Some(path) = file_dialog(self.hwnd, false, None)? {
            modules::install_local(&path)?;
            self.status_text(text::INSTALLED);
        }
        Ok(())
    }

    fn tick_module_download(&mut self) -> Result<()> {
        let Some(receiver) = &self.module_download else {
            return Ok(());
        };
        let outcome = match receiver.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return Ok(()),
            Err(error) => Err(error.to_string()),
        };
        unsafe { win::KillTimer(self.hwnd, MODULE_DOWNLOAD_TICK) };
        self.module_download = None;
        outcome.map_err(|error| modules::text::DOWNLOAD_ERROR.with(error))?;
        self.status_text(modules::text::INSTALLED);
        Ok(())
    }

    fn controls(&mut self, id: u16) -> Result<()> {
        if let Some(entry) = crate::catalog::entry(id) {
            return self.insert_command(entry);
        }
        if self.flow.active {
            match id {
                SEARCH | FIND_NEXT | COORDS | TEMPLATES | RECORD => return Ok(()),
                _ => {}
            }
        }
        match id {
            FLOW if self.job.is_none() && !self.recording => self.toggle_flow()?,
            UNDO if self.job.is_none() && !self.recording => self.undo()?,
            NEW => {
                if self.allow_replace()? {
                    self.set_source(None, "");
                }
            }
            OPEN => {
                if self.allow_replace()?
                    && let Some(path) = file_dialog(self.hwnd, false, None)?
                {
                    self.load(path)?;
                }
            }
            FIRST_RECENT..=LAST_RECENT => {
                if let Some(path) = self
                    .recent
                    .paths()
                    .get(usize::from(id - FIRST_RECENT))
                    .cloned()
                    && self.allow_replace()?
                {
                    self.load(path)?;
                }
            }
            SAVE | SAVE_AS => {
                self.save(id == SAVE_AS)?;
            }
            EXIT => unsafe {
                win::PostMessageW(self.hwnd, WM_CLOSE, 0, 0);
            },
            RUN | CHECK => self.start_job(id == CHECK, false, false)?,
            STEP => {
                if let Some(job) = &mut self.job {
                    if job.pause_confirmed && job.deadline.is_none() {
                        job.pause_confirmed = false;
                        job.command(b"step\n");
                        self.view.mark_paused_line(None);
                        self.status_text(text::STEPPING);
                        self.update_controls();
                    }
                } else {
                    self.start_job(false, false, true)?;
                }
            }
            VARIABLES => unsafe {
                win::PostMessageW(self.hwnd, SHOW_VARIABLES, 0, 0);
            },
            RUN_OPTIONS => self.show_run_options()?,
            STOP => {
                if self.recording {
                    self.finish_recording();
                }
                if let Some(job) = &mut self.job {
                    job.stop();
                    self.view.mark_paused_line(None);
                    self.status_text(text::STOPPING);
                    self.update_controls();
                }
            }
            PAUSE => {
                if let Some(job) = &mut self.job
                    && job.stdin.is_some()
                    && job.deadline.is_none()
                {
                    job.paused = !job.paused;
                    job.pause_confirmed = false;
                    job.command(if job.paused { b"pause\n" } else { b"resume\n" });
                    let paused = job.paused;
                    self.update_controls();
                    if !paused {
                        self.view.mark_paused_line(None);
                        self.status_text(text::RUNNING);
                    }
                }
            }
            RECORD => {
                if self.job.is_some() {
                    return Ok(());
                }
                if self.recording {
                    self.finish_recording();
                } else {
                    recorder::start(self.record_move)?;
                    self.recording = true;
                    self.update_controls();
                    self.status_text(text::RECORDING);
                    unsafe {
                        win::SetTimer(self.hwnd, TICK, 120, ptr::null());
                    }
                }
            }
            INTERFACE_LANGUAGE => self.choose_language()?,
            MODULES => self.show_modules()?,
            RECORD_MOVE => {
                self.record_move = !self.record_move;
                unsafe {
                    CheckMenuItem(
                        GetMenu(self.hwnd),
                        u32::from(id),
                        if self.record_move { 8 } else { 0 },
                    );
                }
            }
            MINIMIZE_TO_TRAY => {
                self.tray.toggle()?;
                unsafe {
                    CheckMenuItem(
                        GetMenu(self.hwnd),
                        u32::from(id),
                        if self.tray.enabled { 8 } else { 0 },
                    );
                }
            }
            WINDOWS => {
                if self.job.is_some() || self.recording {
                    return Ok(());
                }
                let list = crate::desktop::windows();
                let choices = std::iter::once(text::DESKTOP.get().to_owned())
                    .chain(
                        list.iter()
                            .map(|(h, pid, title)| format!("{title}  [{h}, PID {pid}]")),
                    )
                    .collect::<Vec<_>>();
                if let Some(selection) = dialog(
                    self.hwnd,
                    text::WINDOW_TARGET.get(),
                    text::WINDOW_TARGET_PROMPT.get(),
                    Input::Choices(&choices, 0),
                    0,
                    None,
                )? {
                    let i = selection.parse::<usize>().unwrap_or(0);
                    self.target = if i == 0 {
                        (0, 0)
                    } else {
                        let (h, pid, _) = &list[i - 1];
                        (*h, *pid)
                    };
                    if i == 0 {
                        self.status_text(text::INPUT_TARGET_DESKTOP);
                    } else {
                        self.status_value(text::INPUT_TARGET, &choices[i]);
                    }
                    self.view.set_target(if i == 0 {
                        text::DESKTOP.get()
                    } else {
                        &list[i - 1].2
                    });
                }
            }
            GEOMETRY => {
                if self.job.is_some() || self.recording {
                    return Ok(());
                }
                let (target, pid) = self.target;
                if target == 0 || win::pid(target).0 != pid {
                    return Err(text::SELECT_WINDOW.get().into());
                }
                let rect = win::rect(target, false)?;
                let initial = format!(
                    "{}, {}, {}, {}",
                    rect.left,
                    rect.top,
                    rect.width(),
                    rect.height()
                );
                if let Some(input) = dialog(
                    self.hwnd,
                    text::GEOMETRY.get(),
                    text::GEOMETRY_PROMPT.get(),
                    Input::Text(&initial),
                    0,
                    None,
                )? {
                    let numbers = input
                        .split(',')
                        .map(|n| n.trim().parse::<i32>())
                        .collect::<std::result::Result<Vec<_>, _>>();
                    let numbers = numbers.map_err(|_| text::GEOMETRY_INVALID.get())?;
                    let [x, y, width, height] = numbers.as_slice() else {
                        return Err(text::GEOMETRY_INVALID.get().into());
                    };
                    if *width <= 0 || *height <= 0 {
                        return Err(text::GEOMETRY_POSITIVE.get().into());
                    }
                    if win::pid(target).0 != pid {
                        return Err(text::WINDOW_CLOSED.get().into());
                    }
                    win::require(
                        unsafe { win::SetWindowPos(target, 0, *x, *y, *width, *height, 0x14) } != 0,
                        "SetWindowPos",
                    )?;
                    self.status_text(text::GEOMETRY_APPLIED);
                }
            }
            TEMPLATES => {
                if self.job.is_some() || self.recording {
                    return Ok(());
                }
                let items = crate::templates::ITEMS;
                let choices: Vec<_> = items
                    .iter()
                    .map(|(name, _)| name.get().to_owned())
                    .collect();
                let Some(index) = dialog(
                    self.hwnd,
                    text::TEMPLATES.get(),
                    text::TEMPLATES_PROMPT.get(),
                    Input::Choices(&choices, 0),
                    0,
                    None,
                )?
                .and_then(|value| value.parse::<usize>().ok()) else {
                    return Ok(());
                };
                if let Some((_, template)) = items.get(index) {
                    crate::templates::insert(self.source, template);
                    self.dirty = true;
                    self.caption();
                    unsafe {
                        // Handle EN_CHANGE after the editor state borrow is released.
                        win::PostMessageW(
                            self.hwnd,
                            0x111,
                            0x0300_0000 | usize::from(SOURCE),
                            self.source,
                        );
                        win::SetFocus(self.source);
                    }
                }
            }
            COORDS => {
                if self.job.is_some() || self.recording {
                    return Ok(());
                }
                let mut p = win::cursor()?;
                if self.target.0 != 0 {
                    win::require(
                        unsafe { win::ScreenToClient(self.target.0, &mut p) } != 0,
                        text::WINDOW_COORDINATES.get(),
                    )?;
                }
                send(
                    self.source,
                    EM_REPLACESEL,
                    1,
                    win::wide(&format!("{}, {}", p.x, p.y)).as_ptr() as isize,
                );
                self.dirty = true;
                self.caption();
            }
            SEARCH => self.search.open()?,
            FIND_NEXT => self.status(self.search.repeat(self.source)),
            GO_TO_ERROR if self.job.is_none() && !self.recording => self.go_to_error()?,
            CLEAR => {
                self.lines.clear();
                self.refresh_log();
            }
            LOG_SAVE => {
                if let Some(path) = file_dialog(self.hwnd, true, Some(Path::new("journal.txt")))? {
                    win::save_file(&path, edit_text(self.log, MAX_SOURCE)?.as_bytes())?;
                }
            }
            TOP => {
                self.pin = !self.pin;
                unsafe {
                    win::SetWindowPos(self.hwnd, if self.pin { -1 } else { -2 }, 0, 0, 0, 0, 3);
                }
            }
            _ => {}
        }
        Ok(())
    }
    fn insert_command(&mut self, entry: crate::catalog::Entry) -> Result<()> {
        if self.job.is_some() || self.recording {
            return Ok(());
        }
        if self.flow.active {
            self.flow.insert_command(entry)?;
            self.caption();
            Ok(())
        } else if let Some(code) = entry.code {
            crate::templates::insert(self.source, code);
            self.dirty = true;
            self.caption();
            unsafe {
                win::PostMessageW(
                    self.hwnd,
                    0x111,
                    0x0300_0000 | usize::from(SOURCE),
                    self.source,
                );
                win::SetFocus(self.source);
            }
            Ok(())
        } else {
            Ok(())
        }
    }
    fn choose_language(&mut self) -> Result<()> {
        let names = Locale::ALL.map(|locale| locale.name().to_owned());
        if let Some(index) = dialog(
            self.hwnd,
            text::INTERFACE_LANGUAGE.get().trim_end_matches('…'),
            text::LANGUAGE_PROMPT.get(),
            Input::Choices(&names, localization::current() as usize),
            0,
            None,
        )?
        .and_then(|value| value.parse::<usize>().ok())
            && let Some(&locale) = Locale::ALL.get(index)
        {
            self.apply_language(locale)?;
            localization::save_preference(self.language_preference.as_deref(), locale)
                .map_err(|err| format!("{}\n{err}", text::LANGUAGE_SAVE_ERROR.get()))?;
        }
        Ok(())
    }
    fn apply_language(&mut self, locale: Locale) -> Result<()> {
        let previous = localization::current();
        if locale == previous {
            return Ok(());
        }
        localization::set_current(locale);
        if let Err(error) = self.rebuild_menu() {
            localization::set_current(previous);
            return Err(error);
        }
        if let Some(job) = &mut self.job {
            job.sync_locale();
        }
        self.tabs.localize();
        self.view.localize(self.target.0 == 0);
        self.flow.localize();
        for (control, label) in [
            (self.run, text::RUN),
            (self.check, text::CHECK),
            (self.stop, text::STOP),
            (
                self.flow_button,
                if self.flow.active {
                    text::CODE
                } else {
                    text::FLOW
                },
            ),
            (
                self.run_options_button,
                if self.run_options.is_custom() {
                    text::CUSTOM_RUN_OPTIONS
                } else {
                    text::RUN_OPTIONS
                },
            ),
        ] {
            set_text(control, label.get());
        }
        self.refresh_status();
        self.caption();
        self.update_controls();
        self.layout();
        Ok(())
    }
    fn show_command_catalog(&mut self, point: isize) -> Result<()> {
        let at = if point == -1 {
            let rect = win::rect(self.source, false)?;
            win::Point {
                x: rect.left + 12,
                y: rect.top + 12,
            }
        } else {
            win::Point {
                x: point as i16 as i32,
                y: (point >> 16) as i16 as i32,
            }
        };
        if let Some(entry) = crate::catalog::choose(self.hwnd, at)? {
            self.insert_command(entry)?;
        }
        Ok(())
    }
    fn request_close(&mut self) -> Result<()> {
        if self.close_after_stop {
            return Ok(());
        }
        if !self.tray.enabled {
            return self.close();
        }
        match tray::close_dialog(self.hwnd)? {
            tray::Action::Minimize => {
                if !self.tray.hide(self.hwnd) {
                    unsafe { win::ShowWindow(self.hwnd, 6) };
                }
                Ok(())
            }
            tray::Action::Exit => self.close(),
            tray::Action::Cancel => Ok(()),
        }
    }
    fn close(&mut self) -> Result<()> {
        if let Some(job) = &mut self.job {
            self.close_after_stop = true;
            job.stop();
            return Ok(());
        }
        if self.recording {
            self.finish_recording();
        }
        if self.is_modified() {
            self.tray.show(self.hwnd);
        }
        if self.allow_replace()? {
            self.clear_recovery();
            unsafe {
                win::DestroyWindow(self.hwnd);
            }
        }
        Ok(())
    }
}
struct OwnedMenu(Handle);

impl OwnedMenu {
    fn new(popup: bool) -> Result<Self> {
        let handle = unsafe {
            if popup {
                win::CreatePopupMenu()
            } else {
                win::CreateMenu()
            }
        };
        win::require(
            handle != 0,
            if popup {
                "CreatePopupMenu"
            } else {
                "CreateMenu"
            },
        )?;
        Ok(Self(handle))
    }
}

impl Drop for OwnedMenu {
    fn drop(&mut self) {
        unsafe { DestroyMenu(self.0) };
    }
}

fn menu_group(menu: Handle, name: &str, items: &[(&str, u16)]) -> Result<Handle> {
    let sub = OwnedMenu::new(true)?;
    for &(title, id) in items {
        win::require(
            unsafe { win::AppendMenuW(sub.0, 0, usize::from(id), win::wide(title).as_ptr()) } != 0,
            "AppendMenuW",
        )?;
    }
    win::require(
        unsafe { win::AppendMenuW(menu, 0x10, sub.0 as usize, win::wide(name).as_ptr()) } != 0,
        "AppendMenuW",
    )?;
    let handle = sub.0;
    std::mem::forget(sub);
    Ok(handle)
}
unsafe extern "system" fn main_proc(hwnd: Handle, message: u32, w: usize, l: isize) -> isize {
    if message == SHOW_VARIABLES {
        if unsafe { IsWindowEnabled(hwnd) } == 0 {
            return 0;
        }
        let variables = EDITOR.with(|editor| {
            editor
                .try_borrow()
                .ok()?
                .as_ref()?
                .job
                .as_ref()
                .filter(|job| job.pause_confirmed && job.deadline.is_none())
                .map(|job| job.variables.clone())
        });
        if let Some(variables) = variables {
            let content = if variables.is_empty() {
                text::NO_VARIABLES.get()
            } else {
                &variables
            };
            if let Err(message) = dialog(
                hwnd,
                text::VARIABLES.get(),
                "",
                Input::ReadOnly(content),
                0,
                None,
            ) {
                error(hwnd, &message);
            }
        }
        return 0;
    }
    if let Some(result) = crate::messages::handle(message, w, l) {
        return result;
    }
    if let Some(result) = editor_view::paint(hwnd, message, w, l) {
        return result;
    }
    if message == 0x24 {
        // MINMAXINFO contains five POINTs. The fourth is ptMinTrackSize.
        let points = unsafe { &mut *(l as *mut [win::Point; 5]) };
        let dpi = unsafe { win::GetDpiForWindow(hwnd) }.max(96) as i32;
        points[3].x = 640 * dpi / 96;
        points[3].y = 390 * dpi / 96;
        return 0;
    }
    if message == 2 {
        tray::remove_icon(hwnd);
        unsafe {
            for (id, _, _) in GLOBAL_HOTKEYS {
                win::UnregisterHotKey(hwnd, i32::from(id));
            }
            win::PostQuitMessage(0);
        }
        return 0;
    }
    let handled = EDITOR.with(|cell| {
        let Ok(mut state) = cell.try_borrow_mut() else {
            return false;
        };
        let Some(e) = state.as_mut() else {
            return false;
        };
        let id = (w & 0xffff) as u16;
        let res = match message {
            WM_SYSCOMMAND if w & 0xfff0 == SC_MINIMIZE && e.tray.enabled => {
                if !e.tray.hide(hwnd) {
                    return false;
                }
                Ok(())
            }
            m if m == e.tray.taskbar_created && m != 0 => {
                e.tray.taskbar_recreated(hwnd);
                Ok(())
            }
            tray::CALLBACK => e
                .tray
                .callback(hwnd, l)
                .and_then(|exit| if exit { e.close() } else { Ok(()) }),
            m if m == e.search.message => {
                match e
                    .search
                    .action(l, e.source, e.job.is_none() && !e.recording)
                {
                    Ok((status, changed)) => {
                        e.status(status);
                        if changed {
                            e.dirty = true;
                            e.caption();
                            e.view.schedule_refresh();
                        }
                        Ok(())
                    }
                    Err(message) => Err(message),
                }
            }
            5 => {
                e.layout();
                Ok(())
            }
            0x111 if id == OUTLINE => {
                if w >> 16 == 1 {
                    e.view.jump_to_selection();
                } else if w >> 16 == 2 {
                    unsafe { win::SetFocus(e.source) };
                }
                Ok(())
            }
            0x02e0 => {
                let r = unsafe { &*(l as *const Rect) };
                position(hwnd, r.left, r.top, r.width(), r.height());
                e.layout();
                Ok(())
            }
            0x111 if id == SOURCE => {
                if w >> 16 == 0x300 && !e.opening {
                    e.dirty = true;
                    e.caption();
                    e.view.schedule_refresh();
                }
                Ok(())
            }
            0x111 => e.controls(id),
            0x004e if e.tabs.is_selection(l) => e.tabs.select(e.hwnd).map(|()| e.layout()),
            remote::tabs::MOVE_PANEL => e.tabs.move_panel(e.hwnd, w as Handle, l).map(|()| {
                let panel = e.tabs.panel();
                if panel != 0 {
                    e.tray.show(e.hwnd);
                    unsafe {
                        if win::IsIconic(e.hwnd) != 0 {
                            win::ShowWindow(e.hwnd, 9);
                        }
                        win::SetForegroundWindow(e.hwnd);
                    }
                    remote::focus(panel);
                }
                e.layout();
            }),
            0x007b if w as Handle == e.source && e.job.is_none() && !e.recording => {
                e.show_command_catalog(l)
            }
            0x113 if w == TICK => {
                e.tick();
                Ok(())
            }
            0x113 if w == MODULE_DOWNLOAD_TICK => e.tick_module_download(),
            0x113 if w == RECOVERY_TICK => {
                e.save_recovery();
                Ok(())
            }
            0x113 if w == REFRESH => {
                if e.flow.active {
                    unsafe { win::KillTimer(hwnd, REFRESH) };
                } else {
                    e.view.refresh();
                }
                Ok(())
            }
            0x312
                if GLOBAL_HOTKEYS
                    .iter()
                    .any(|&(id, _, _)| usize::from(id) == w) =>
            {
                if id == STOP || unsafe { IsWindowEnabled(hwnd) } != 0 {
                    e.controls(id)
                } else {
                    Ok(())
                }
            }
            WM_CLOSE => e.request_close(),
            FINISH_EXIT => e.close(),
            _ => return false,
        };
        if let Err(message) = res {
            e.status(&message);
            error(hwnd, &message);
        }
        true
    });
    if handled {
        0
    } else {
        unsafe { win::DefWindowProcW(hwnd, message, w, l) }
    }
}
pub fn start(path: Option<PathBuf>, args: String) -> Result<()> {
    win::require(
        unsafe { win::LoadLibraryExW(win::wide("msftedit.dll").as_ptr(), 0, 0x800) } != 0,
        "Rich Edit",
    )?;
    register("CmsDeskEditor", main_proc, 6, 0)?;
    let hwnd = top_window(
        "CmsDeskEditor",
        "CmsDesk",
        0,
        1100,
        670,
        WS_OVERLAPPED | WS_CLIPCHILDREN,
    )?;
    let mut editor = Editor::new(hwnd, args)?;
    if let Err(message) = editor.start_recovery(path.is_none()) {
        editor.status_value(text::DRAFT_ERROR, message);
    }
    editor.caption();
    let unavailable = GLOBAL_HOTKEYS
        .into_iter()
        .filter_map(|(id, key, label)| {
            (unsafe { win::RegisterHotKey(hwnd, i32::from(id), 0x4003, key) } == 0).then_some(label)
        })
        .collect::<Vec<_>>();
    if !unavailable.is_empty() {
        editor.status_value(text::HOTKEY_UNAVAILABLE, unavailable.join(", "));
    }
    if let Some(path) = path {
        match editor.load(path) {
            Ok(()) => editor.start_job(false, true, false)?,
            Err(e) => editor.status(&e),
        }
    }
    let source = editor.source;
    EDITOR.set(Some(editor));
    unsafe {
        win::ShowWindow(hwnd, 5);
        win::SetFocus(source);
    }
    let mut message = Msg::default();
    loop {
        let result = unsafe { win::GetMessageW(&mut message, 0, 0, 0) };
        if result == 0 {
            break;
        }
        win::require(result > 0, "GetMessageW")?;
        let (tab_panel, panel, search) = EDITOR.with_borrow(|e| {
            e.as_ref().map_or((0, 0, 0), |e| {
                (e.tabs.panel(), e.tabs.input_panel(), e.search.handle)
            })
        });
        if remote::preprocess(panel, &mut message) {
            continue;
        }
        let search_input = remote::has_input(search, message.hwnd);
        if tab_panel == 0
            && message.message == 0x100
            && !remote::has_input(panel, message.hwnd)
            && (remote::has_input(hwnd, message.hwnd) || search_input)
        {
            let key = message.w;
            let ctrl = unsafe { win::GetKeyState(17) } < 0;
            let shift = unsafe { win::GetKeyState(16) } < 0;
            let command = match (key, ctrl, shift) {
                (0x5a, true, false)
                    if unsafe { win::GetKeyState(0x12) } >= 0
                        && EDITOR.with_borrow(|e| {
                            e.as_ref().is_some_and(|e| {
                                if e.flow.active {
                                    message.hwnd == hwnd
                                        || unsafe { IsChild(hwnd, message.hwnd) } != 0
                                } else {
                                    message.hwnd == e.source
                                }
                            })
                        }) =>
                {
                    UNDO
                }
                (0x74, false, false) => RUN,
                (0x74, true, false) => RUN_OPTIONS,
                (0x74, false, true) => STOP,
                (0x79, false, false) => STEP,
                (0x53, true, false) => SAVE,
                (0x53, true, true) => SAVE_AS,
                (0x4f, true, false) => OPEN,
                (0x4e, true, false) => NEW,
                (0x46 | 0x48, true, false) => SEARCH,
                (0x72, false, false) => FIND_NEXT,
                (0x51, true, true) => COORDS,
                _ => 0,
            };
            if command != 0 {
                send(hwnd, 0x111, usize::from(command), 0);
                continue;
            }
        }
        if search_input && unsafe { win::IsDialogMessageW(search, &mut message) } != 0 {
            continue;
        }
        unsafe {
            win::TranslateMessage(&message);
            win::DispatchMessageW(&message);
        }
    }
    EDITOR.take();
    Ok(())
}
enum Input<'a> {
    Text(&'a str),
    Script(&'a str),
    ReadOnly(&'a str),
    Coordinates(&'a str, (Handle, u32)),
    Choices(&'a [String], usize),
    Notice(&'a [(u16, &'a str)]),
}

const PICK_COORDINATES: u16 = 4;

struct CoordinatePicker {
    live: Handle,
    status: Handle,
    target: (Handle, u32),
    cursor: Option<(i32, i32)>,
    capture: Option<CoordinateCapture>,
}

impl CoordinatePicker {
    fn position(&self, mut point: win::Point) -> Option<(i32, i32)> {
        let (target, pid) = self.target;
        (target == 0
            || (win::pid(target).0 == pid
                && unsafe { win::ScreenToClient(target, &mut point) } != 0))
            .then_some((point.x, point.y))
    }
}

struct CoordinateCapture {
    hook: Handle,
    point: Option<win::Point>,
    released: bool,
}

impl Drop for CoordinateCapture {
    fn drop(&mut self) {
        unsafe { win::UnhookWindowsHookEx(self.hook) };
    }
}

unsafe extern "system" fn coordinate_mouse(code: i32, w: usize, l: isize) -> isize {
    if code == 0 && l != 0 && matches!(w, 0x201 | 0x202) {
        let handled = DIALOG.with(|cell| {
            let Ok(mut dialog) = cell.try_borrow_mut() else {
                return false;
            };
            let Some(capture) = dialog
                .as_mut()
                .and_then(|d| d.picker.as_mut())
                .and_then(|p| p.capture.as_mut())
                .filter(|c| !c.released)
            else {
                return false;
            };
            if w == 0x201 && capture.point.is_none() {
                // The hook data is valid for the duration of this callback.
                capture.point = Some(unsafe { (*(l as *const win::MouseHook)).point });
            } else if w == 0x202 && capture.point.is_some() {
                capture.released = true;
            } else {
                return false;
            }
            true
        });
        if handled {
            return 1;
        }
    }
    unsafe { win::CallNextHookEx(0, code, w, l) }
}

struct Dialog {
    handle: Handle,
    input: Handle,
    choices: bool,
    worker_locale: Option<Locale>,
    notice: bool,
    picker: Option<CoordinatePicker>,
    initial: String,
    timeout: u32,
    started: Instant,
    result: Option<String>,
    done: bool,
}
thread_local! {static DIALOG:RefCell<Option<Dialog>>=const{RefCell::new(None)};}
unsafe extern "system" fn dialog_proc(hwnd: Handle, msg: u32, w: usize, l: isize) -> isize {
    if msg == 0x002b && l != 0 && w == 3 {
        return theme::draw_choice(l);
    }
    if let Some(result) = theme::paint_window(hwnd, msg, w, l) {
        return result;
    }
    let used = DIALOG.with(|cell| {
        let Ok(mut a) = cell.try_borrow_mut() else {
            return false;
        };
        let Some(d) = a.as_mut().filter(|d| d.handle == hwnd) else {
            return false;
        };
        match msg {
            0x111 if d.notice && w >> 16 == 0 && matches!(w as u16, 1 | 2 | 6 | 7) => {
                d.result = Some((w as u16).to_string());
                d.done = true;
                true
            }
            0x111 if w as u16 == PICK_COORDINATES && w >> 16 == 0 => {
                if let Some(picker) = d.picker.as_mut()
                    && picker.capture.is_none()
                {
                    let hook = unsafe { win::SetWindowsHookExW(14, coordinate_mouse, module(), 0) };
                    if hook == 0 {
                        set_text(picker.status, text::PICK_ERROR.get());
                    } else {
                        picker.capture = Some(CoordinateCapture {
                            hook,
                            point: None,
                            released: false,
                        });
                        set_text(picker.status, text::PICK_PROMPT.get());
                    }
                }
                true
            }
            0x111 if w as u16 == 1 || (w as u16 == 3 && w >> 16 == 2 && d.choices) => {
                if d.picker.as_ref().is_some_and(|p| p.capture.is_some()) {
                    return true;
                }
                d.result = if d.choices {
                    let index = send(d.input, 0x188, 0, 0);
                    (index >= 0).then(|| index.to_string())
                } else {
                    edit_text(d.input, MAX_SOURCE).ok()
                };
                d.done = true;
                true
            }
            0x111 if w as u16 == 2 => {
                if let Some(picker) = d.picker.as_mut()
                    && picker.capture.take().is_some()
                {
                    set_text(picker.status, text::PICK_CANCELLED.get());
                } else {
                    d.done = true;
                }
                true
            }
            0x113 => {
                let locale = localization::current();
                if d.worker_locale.is_some_and(|previous| previous != locale) {
                    d.worker_locale = Some(locale);
                    let title = if d.choices { text::CHOICE } else { text::INPUT };
                    set_text(hwnd, title.for_locale(locale));
                    for (id, label) in [(1, text::OK), (2, text::CANCEL)] {
                        set_text(unsafe { GetDlgItem(hwnd, id) }, label.for_locale(locale));
                    }
                }
                if let Some(picker) = d.picker.as_mut() {
                    let cursor = win::cursor().ok().and_then(|p| picker.position(p));
                    if cursor != picker.cursor {
                        picker.cursor = cursor;
                        let label = if picker.target.0 == 0 {
                            text::SCREEN.get()
                        } else {
                            text::WINDOW.get()
                        };
                        let text = cursor.map_or_else(
                            || format!("{label}   X: —   Y: —"),
                            |(x, y)| format!("{label}   X: {x}   Y: {y}"),
                        );
                        set_text(picker.live, &text);
                    }
                    if let Some(point) = picker
                        .capture
                        .as_ref()
                        .filter(|c| c.released)
                        .and_then(|c| c.point)
                    {
                        picker.capture = None;
                        if let Some((x, y)) = picker.position(point) {
                            set_text(d.input, &format!("{x}, {y}"));
                            set_text(picker.status, text::PICK_DONE.get());
                            unsafe { win::SetFocus(d.input) };
                            send(d.input, EM_SETSEL, 0, -1);
                        } else {
                            set_text(picker.status, text::TARGET_UNAVAILABLE.get());
                        }
                    }
                }
                if d.timeout > 0
                    && !d.choices
                    && d.started.elapsed() >= Duration::from_millis(d.timeout.into())
                    && edit_text(d.input, MAX_SOURCE).is_ok_and(|t| t == d.initial)
                {
                    d.result = Some(d.initial.clone());
                    d.done = true;
                }
                true
            }
            0x10 => {
                d.done = true;
                true
            }
            _ => false,
        }
    });
    if used {
        0
    } else {
        unsafe { win::DefWindowProcW(hwnd, msg, w, l) }
    }
}
fn dialog(
    parent: Handle,
    title: &str,
    prompt: &str,
    input: Input<'_>,
    timeout: u32,
    control: Option<&Control>,
) -> Result<Option<String>> {
    const STYLE: u32 = 0x00c80000 | WS_CLIPCHILDREN;
    register("CmsDeskDialog", dialog_proc, 16, 0)?;
    let choices = matches!(input, Input::Choices(..));
    let read_only = matches!(input, Input::ReadOnly(_));
    let script = matches!(input, Input::Script(_) | Input::ReadOnly(_));
    let coordinates = matches!(input, Input::Coordinates(..));
    let notice = matches!(input, Input::Notice(_));
    let worker_locale = control.map(|_| localization::current());
    let title = worker_locale.map_or(title, |locale| {
        let title = if choices { text::CHOICE } else { text::INPUT };
        title.for_locale(locale)
    });
    let window = top_window("CmsDeskDialog", title, parent, 560, 180, STYLE)?;
    let disable_owner = parent != 0 && unsafe { IsWindowEnabled(parent) } != 0;
    let execute = (|| -> Result<Option<String>> {
        let d = |px| theme::scale(window, px);
        let width = d(560);
        let label = child(window, "STATIC", prompt, 0x80, 0)?;
        theme::apply_font(label, false);
        let prompt_height = theme::text_height(label, prompt, width - d(32)).max(d(20));
        let long_notice = notice && prompt_height > d(180);
        let prompt_height = prompt_height.min(d(180));
        let input_y = if notice { d(14) } else { d(26) + prompt_height };
        let input_height = match input {
            Input::Choices(..) | Input::Script(_) | Input::ReadOnly(_) => d(190),
            Input::Text(_) | Input::Coordinates(..) => d(28),
            Input::Notice(_) => prompt_height,
        };
        let button_y = input_y + input_height + d(if coordinates { 76 } else { 14 });
        let mut bounds = Rect {
            right: width,
            bottom: button_y + d(46),
            ..Rect::default()
        };
        win::require(
            unsafe { AdjustWindowRectExForDpi(&mut bounds, STYLE, 0, 0, d(96) as u32) } != 0,
            "AdjustWindowRectExForDpi",
        )?;
        let old = win::rect(window, false)?;
        position(
            window,
            old.left + (old.width() - bounds.width()) / 2,
            old.top + (old.height() - bounds.height()) / 2,
            bounds.width(),
            bounds.height(),
        );
        if long_notice {
            unsafe { win::DestroyWindow(label) };
        } else {
            position(label, d(16), d(14), width - d(32), prompt_height);
        }
        let input_ctl = match input {
            Input::Text(value)
            | Input::Coordinates(value, _)
            | Input::Script(value)
            | Input::ReadOnly(value) => {
                let style = if script { WS_VSCROLL | 0x1044 } else { 0x80 }
                    | if read_only { 0x800 } else { 0 };
                let h = child(window, "EDIT", value, WS_BORDER | WS_TABSTOP | style, 3)?;
                theme::field(h, script, true);
                send(h, 0x00c5, MAX_SOURCE, 0);
                send(h, EM_SETSEL, 0, if read_only { 0 } else { -1 });
                h
            }
            Input::Choices(values, selected) => {
                let h = child(
                    window,
                    "LISTBOX",
                    "",
                    WS_BORDER | WS_TABSTOP | WS_VSCROLL | 0x151,
                    3,
                )?;
                theme::field(h, false, false);
                send(h, 0x01a0, 0, d(25) as isize);
                for value in values {
                    send(h, 0x180, 0, win::wide(value).as_ptr() as isize);
                }
                send(h, 0x186, selected, 0);
                h
            }
            Input::Notice(_) if long_notice => {
                let message = prompt.replace("\r\n", "\n").replace('\n', "\r\n");
                let h = child(
                    window,
                    "EDIT",
                    &message,
                    WS_BORDER | WS_TABSTOP | WS_VSCROLL | 0x0844,
                    3,
                )?;
                theme::field(h, false, true);
                h
            }
            Input::Notice(_) => 0,
        };
        if input_ctl != 0 {
            position(input_ctl, d(16), input_y, width - d(32), input_height);
        }
        let picker = if let Input::Coordinates(_, target) = input {
            let button = child(
                window,
                "BUTTON",
                text::PICK_POSITION.get(),
                WS_TABSTOP,
                PICK_COORDINATES,
            )?;
            theme::button(button, false);
            position(button, d(16), input_y + d(36), d(164), d(28));
            let label = if target.0 == 0 {
                text::SCREEN.get()
            } else {
                text::WINDOW.get()
            };
            let live = child(window, "STATIC", &format!("{label}   X: —   Y: —"), 0, 0)?;
            theme::apply_font(live, false);
            position(live, d(192), input_y + d(41), width - d(208), d(23));
            let status = child(window, "STATIC", "", 0, 0)?;
            theme::apply_font(status, false);
            position(status, d(16), input_y + d(69), width - d(32), d(28));
            Some(CoordinatePicker {
                live,
                status,
                target,
                cursor: None,
                capture: None,
            })
        } else {
            None
        };
        let locale = worker_locale.unwrap_or_else(localization::current);
        let default_actions = [
            (1, text::OK.for_locale(locale)),
            (2, text::CANCEL.for_locale(locale)),
        ];
        let actions = if read_only {
            &default_actions[..1]
        } else if let Input::Notice(actions) = input {
            actions
        } else {
            &default_actions
        };
        let mut first_button = 0;
        for (index, &(id, label)) in actions.iter().enumerate() {
            let primary = index == 0;
            let button = child(window, "BUTTON", label, WS_TABSTOP | u32::from(primary), id)?;
            theme::button(button, primary);
            position(
                button,
                width - d(16) - d(104) * (actions.len() - index) as i32 + d(8),
                button_y,
                d(96),
                d(30),
            );
            if primary {
                first_button = button;
            }
        }
        let initial = if let Input::Text(v) | Input::Coordinates(v, _) = input {
            v.to_owned()
        } else {
            String::new()
        };
        if coordinates || timeout > 0 || control.is_some() {
            win::require(
                unsafe { win::SetTimer(window, 1, 50, ptr::null()) } != 0,
                "SetTimer",
            )?;
        }
        let previous = DIALOG.replace(Some(Dialog {
            handle: window,
            input: input_ctl,
            choices,
            worker_locale,
            notice,
            picker,
            initial,
            timeout,
            started: Instant::now(),
            result: None,
            done: false,
        }));
        unsafe {
            if disable_owner {
                win::EnableWindow(parent, 0);
            }
            win::ShowWindow(window, 5);
            win::SetFocus(if notice { first_button } else { input_ctl });
        }
        let mut msg = Msg::default();
        while DIALOG.with_borrow(|d| d.as_ref().is_some_and(|d| !d.done)) {
            if control.is_some_and(Control::stopped) {
                break;
            }
            let n = unsafe { win::GetMessageW(&mut msg, 0, 0, 0) };
            if n <= 0 {
                if n == 0 {
                    unsafe {
                        win::PostQuitMessage(msg.w as i32);
                    }
                }
                break;
            }
            if msg.message == 0x100
                && matches!(msg.w, 13 | 27)
                && (msg.hwnd == window || unsafe { IsChild(window, msg.hwnd) } != 0)
            {
                if script && msg.w == 13 && msg.hwnd == input_ctl {
                    unsafe {
                        win::TranslateMessage(&msg);
                        win::DispatchMessageW(&msg);
                    }
                    continue;
                }
                let focus_id = unsafe { win::GetDlgCtrlID(msg.hwnd) } as u16;
                let command = if msg.w == 27 {
                    2
                } else if actions.iter().any(|&(id, _)| id == focus_id)
                    || coordinates && focus_id == PICK_COORDINATES
                {
                    focus_id
                } else {
                    actions[0].0
                };
                send(window, 0x111, command.into(), 0);
                continue;
            }
            if unsafe { win::IsDialogMessageW(window, &mut msg) } == 0 {
                unsafe {
                    win::TranslateMessage(&msg);
                    win::DispatchMessageW(&msg);
                }
            }
        }
        Ok(DIALOG.replace(previous).and_then(|d| d.result))
    })();
    unsafe {
        if disable_owner {
            win::EnableWindow(parent, 1);
        }
        win::DestroyWindow(window);
        if disable_owner {
            win::SetForegroundWindow(parent);
        }
    }
    if control.is_some_and(Control::stopped) {
        Err(text::STOPPED.get().into())
    } else {
        execute
    }
}
pub fn script_input(
    prompt: &str,
    initial: &str,
    timeout: u32,
    control: &Control,
) -> Result<String> {
    Ok(dialog(
        0,
        text::INPUT.get(),
        prompt,
        Input::Text(initial),
        timeout,
        Some(control),
    )?
    .unwrap_or_default())
}
pub fn script_choice(prompt: &str, items: &[String], control: &Control) -> Result<i32> {
    Ok(dialog(
        0,
        text::CHOICE.get(),
        prompt,
        Input::Choices(items, 0),
        0,
        Some(control),
    )?
    .and_then(|s| s.parse::<i32>().ok())
    .map_or(0, |x| x + 1))
}

#[cfg(test)]
mod catalog_tests {
    use super::*;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetMenuItemID(menu: Handle, position: i32) -> u32;
        fn GetMenuStringW(menu: Handle, item: u32, output: *mut u16, size: i32, flags: u32) -> i32;
        fn GetMenuState(menu: Handle, item: u32, flags: u32) -> u32;
        fn GetLastActivePopup(hwnd: Handle) -> Handle;
    }

    unsafe extern "system" fn choose_close_action(hwnd: Handle, _: u32, button: usize, _: u32) {
        let dialog = unsafe { GetLastActivePopup(hwnd) };
        if dialog != hwnd && dialog != 0 && unsafe { win::IsWindowVisible(dialog) } != 0 {
            unsafe { win::KillTimer(hwnd, button) };
            send(dialog, 0x0111, button, 0);
        }
    }

    #[test]
    fn settings_menu_changes_language_in_place_and_saves_choice() {
        thread_local! {
            static PICKER_MATCHES: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
        }

        unsafe extern "system" fn inspect_picker(hwnd: Handle, _: u32, timer: usize, _: u32) {
            let controls = DIALOG
                .with_borrow(|state| state.as_ref().map(|dialog| (dialog.handle, dialog.input)));
            let Some((dialog, list)) = controls else {
                return;
            };
            let active = localization::current();
            let selected = send(list, 0x0188, 0, 0);
            let options_match = Locale::ALL.iter().enumerate().all(|(index, locale)| {
                let mut label = [0u16; 32];
                let length = send(list, 0x018a, index, 0);
                if !(0..32).contains(&length) {
                    return false;
                }
                send(list, 0x0189, index, label.as_mut_ptr() as isize);
                String::from_utf16_lossy(&label[..length as usize]) == locale.name()
            });
            PICKER_MATCHES.set(
                win::title(dialog) == "Interface language"
                    && send(list, 0x018b, 0, 0) == Locale::ALL.len() as isize
                    && Locale::ALL.get(selected as usize) == Some(&active)
                    && options_match,
            );
            unsafe { win::KillTimer(hwnd, timer) };
            if timer == 100 {
                send(list, 0x0186, Locale::Spanish as usize, 0);
                send(dialog, 0x0111, 1, 0);
            } else {
                send(dialog, 0x0111, 2, 0);
            }
        }

        let library = unsafe { win::LoadLibraryExW(win::wide("msftedit.dll").as_ptr(), 0, 0x800) };
        assert_ne!(library, 0);
        register("CmsDeskLanguageTest", main_proc, 6, 0).unwrap();
        let hwnd = top_window("CmsDeskLanguageTest", "", 0, 1000, 600, WS_OVERLAPPED).unwrap();
        let mut editor = Editor::new(hwnd, String::new()).unwrap();
        let dir = std::env::temp_dir().join(format!("cmsdesk-picker-{}", std::process::id()));
        let preference = dir.join("interface-language.txt");
        editor.language_preference = Some(preference.clone());
        editor.set_source(None, "WAIT(1)");
        send(editor.source, EM_SETSEL, 0, -1);
        send(
            editor.source,
            EM_REPLACESEL,
            1,
            win::wide("WAIT(2)").as_ptr() as isize,
        );
        editor.dirty = true;
        let source = editor.source;
        let run = editor.run;
        EDITOR.set(Some(editor));
        unsafe { win::ShowWindow(hwnd, 5) };
        assert_ne!(
            unsafe { GetMenuState(GetMenu(hwnd), INTERFACE_LANGUAGE.into(), 0) },
            u32::MAX
        );
        assert_ne!(
            unsafe { win::SetTimer(hwnd, 99, 10, inspect_picker as *const _) },
            0
        );
        send(hwnd, 0x0111, INTERFACE_LANGUAGE.into(), 0);
        assert!(!preference.exists());
        assert_eq!(localization::current(), Locale::English);
        assert_ne!(
            unsafe { win::SetTimer(hwnd, 100, 10, inspect_picker as *const _) },
            0
        );
        send(hwnd, 0x0111, INTERFACE_LANGUAGE.into(), 0);
        assert_eq!(localization::current(), Locale::Spanish);
        assert_eq!(std::fs::read_to_string(&preference).unwrap(), "es");
        assert_eq!(edit_text(run, 80).unwrap(), text::RUN.get());
        assert!(edit_text(hwnd, 120).unwrap().starts_with("* "));
        assert!(edit_text(hwnd, 120).unwrap().contains(text::UNTITLED.get()));
        assert_eq!(edit_text(source, 80).unwrap(), "WAIT(2)");
        assert_ne!(send(source, 0x00c6, 0, 0), 0); // EM_CANUNDO
        let mut label = [0u16; 80];
        let length = unsafe {
            GetMenuStringW(
                GetMenu(hwnd),
                4,
                label.as_mut_ptr(),
                label.len() as i32,
                MF_BYPOSITION,
            )
        };
        assert_eq!(
            String::from_utf16_lossy(&label[..length as usize]),
            text::SETTINGS.get()
        );
        unsafe {
            win::KillTimer(hwnd, 99);
            win::DestroyWindow(hwnd);
        }
        EDITOR.take();
        assert!(PICKER_MATCHES.get());
        std::fs::remove_file(preference).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn close_dialog_and_tray_setting_control_window_behavior() {
        let library = unsafe { win::LoadLibraryExW(win::wide("msftedit.dll").as_ptr(), 0, 0x800) };
        assert_ne!(library, 0);
        register("CmsDeskTrayTest", main_proc, 6, 0).unwrap();
        let hwnd = top_window("CmsDeskTrayTest", "", 0, 1000, 600, WS_OVERLAPPED).unwrap();
        let mut editor = Editor::new(hwnd, String::new()).unwrap();
        let dir = std::env::temp_dir().join(format!("cmsdesk-tray-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let preference = dir.join("minimize-to-tray.txt");
        editor.tray = Tray::new(Some(preference.clone()));
        assert!(editor.tray.enabled);
        assert!(!preference.exists());
        EDITOR.set(Some(editor));
        unsafe { win::ShowWindow(hwnd, 5) };

        let choose = |button| {
            let timer = unsafe { win::SetTimer(hwnd, button, 10, choose_close_action as *const _) };
            assert_eq!(timer, button);
            send(hwnd, WM_CLOSE, 0, 0);
        };
        choose(2);
        assert_ne!(unsafe { win::IsWindowVisible(hwnd) }, 0);
        assert_eq!(unsafe { win::IsIconic(hwnd) }, 0);

        choose(100);
        if unsafe { win::IsWindowVisible(hwnd) } == 0 {
            send(hwnd, tray::CALLBACK, 0, 0x0001_0202);
        } else {
            assert_ne!(unsafe { win::IsIconic(hwnd) }, 0);
            unsafe { win::ShowWindow(hwnd, 9) };
        }
        assert_ne!(unsafe { win::IsWindowVisible(hwnd) }, 0);
        assert_eq!(unsafe { win::IsIconic(hwnd) }, 0);

        send(hwnd, 0x0111, usize::from(MINIMIZE_TO_TRAY), 0);
        assert!(!Tray::new(Some(preference.clone())).enabled);
        let menu_state = unsafe { GetMenuState(GetMenu(hwnd), u32::from(MINIMIZE_TO_TRAY), 0) };
        assert_ne!(menu_state, u32::MAX);
        assert_eq!(menu_state & 8, 0);

        send(hwnd, WM_SYSCOMMAND, SC_MINIMIZE, 0);
        assert_ne!(unsafe { win::IsIconic(hwnd) }, 0);
        send(hwnd, WM_CLOSE, 0, 0);
        assert_eq!(unsafe { win::IsWindow(hwnd) }, 0);
        EDITOR.take();
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn editor_menu_inserts_into_code_and_flow() {
        let library = unsafe { win::LoadLibraryExW(win::wide("msftedit.dll").as_ptr(), 0, 0x800) };
        assert_ne!(library, 0);
        register("CmsDeskCatalogTest", main_proc, 6, 0).unwrap();
        let window = top_window("CmsDeskCatalogTest", "", 0, 1000, 600, WS_OVERLAPPED).unwrap();
        let mut editor = Editor::new(window, String::new()).unwrap();
        let command = |prefix: &str| {
            (2000..=u16::MAX)
                .map_while(|id| crate::catalog::entry(id).map(|entry| (id, entry)))
                .find(|(_, entry)| entry.label.get().starts_with(prefix))
                .unwrap()
                .0
        };
        editor.controls(command("SENDMESSAGE ·")).unwrap();
        assert!(
            edit_text(editor.source, MAX_SOURCE)
                .unwrap()
                .contains("SENDMESSAGE($_HWND_SELF")
        );
        editor.toggle_flow().unwrap();
        editor.controls(command("IF / ELSE ·")).unwrap();
        assert!(editor.flow.source().unwrap().contains("ELSE"));
        editor.toggle_flow().unwrap();
        let source = edit_text(editor.source, MAX_SOURCE).unwrap();
        assert!(source.contains("SENDMESSAGE($_HWND_SELF"));
        assert!(source.contains("END_IF"));
        language::compile(&source, Path::new("catalog-test.cms")).unwrap();
        unsafe { win::DestroyWindow(window) };
    }

    #[test]
    fn editor_recovers_the_draft_written_by_its_timer() {
        let library = unsafe { win::LoadLibraryExW(win::wide("msftedit.dll").as_ptr(), 0, 0x800) };
        assert_ne!(library, 0);
        register("CmsDeskDraftTest", main_proc, 6, 0).unwrap();
        let hwnd = top_window("CmsDeskDraftTest", "", 0, 1000, 600, WS_OVERLAPPED).unwrap();
        let mut editor = Editor::new(hwnd, String::new()).unwrap();
        let dir = std::env::temp_dir().join(format!("cmsdesk-draft-editor-{}", std::process::id()));
        editor.recovery = Some(recovery::Recovery::open(&dir, false).unwrap().0);
        let source = editor.source;
        EDITOR.set(Some(editor));
        send(
            source,
            EM_REPLACESEL,
            1,
            win::wide("PRINT(\"draft\")").as_ptr() as isize,
        );
        assert!(EDITOR.with_borrow(|editor| editor.as_ref().unwrap().recovery_active.get()));
        send(hwnd, 0x113, RECOVERY_TICK, 0);
        EDITOR.take();
        unsafe { win::DestroyWindow(hwnd) };

        let (mut slot, draft) = recovery::Recovery::open(&dir, true).unwrap();
        assert_eq!(draft.unwrap().source, "PRINT(\"draft\")");
        slot.clear().unwrap();
        drop(slot);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn last_error_selects_the_line_in_the_current_draft() {
        let library = unsafe { win::LoadLibraryExW(win::wide("msftedit.dll").as_ptr(), 0, 0x800) };
        assert_ne!(library, 0);
        register("CmsDeskDiagnosticTest", main_proc, 6, 0).unwrap();
        let window = top_window("CmsDeskDiagnosticTest", "", 0, 1000, 600, WS_OVERLAPPED).unwrap();
        let mut editor = Editor::new(window, String::new()).unwrap();
        editor.set_source(None, "PRINT(1)\nBAD()\nPRINT(3)");
        let message = r"D:\scripts (demo)\script.cms(2): Unknown command: BAD";
        let (path, line) = diagnostic_location(message).unwrap();
        assert_eq!(path, Path::new(r"D:\scripts (demo)\script.cms"));
        editor.push_log(LogLine {
            text: message.into(),
            error: Some(ErrorLocation {
                path: None,
                document: Some(editor.document),
                line,
            }),
        });
        editor.controls(GO_TO_ERROR).unwrap();
        let mut selection = [0i32; 2];
        send(editor.source, 0x0434, 0, selection.as_mut_ptr() as isize);
        let start = send(editor.source, 0x00bb, 1, 0) as i32;
        assert_eq!(selection, [start, start + 5]);
        editor.set_source(None, "PRINT(1)\nPRINT(2)");
        editor.controls(GO_TO_ERROR).unwrap();
        assert!(
            edit_text(editor.status, MAX_SOURCE)
                .unwrap()
                .contains(text::NO_ERROR_LOCATION.get())
        );
        unsafe { win::DestroyWindow(window) };
    }

    #[test]
    fn recent_menu_reopens_scripts_and_remembers_order() {
        let library = unsafe { win::LoadLibraryExW(win::wide("msftedit.dll").as_ptr(), 0, 0x800) };
        assert_ne!(library, 0);
        register("CmsDeskRecentTest", main_proc, 6, 0).unwrap();
        let window = top_window("CmsDeskRecentTest", "", 0, 1000, 600, WS_OVERLAPPED).unwrap();
        let mut editor = Editor::new(window, String::new()).unwrap();
        let dir = std::env::temp_dir().join(format!("cmsdesk-recent-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let history = dir.join("history.txt");
        let first = dir.join("А & Б.cms");
        let second = dir.join("second.cms");
        std::fs::write(&first, "HALT").unwrap();
        std::fs::write(&second, "WAITMS(1)").unwrap();
        editor.recent = RecentFiles::new(Some(history.clone()));
        let mut other = RecentFiles::new(Some(history.clone()));

        editor.load(first.clone()).unwrap();
        other.record(&second);
        assert_eq!(other.paths(), &[second.clone(), first.clone()]);
        editor.load(second.clone()).unwrap();
        assert_eq!(unsafe { GetMenuItemCount(editor.recent_menu) }, 2);
        let id = unsafe { GetMenuItemID(editor.recent_menu, 1) };
        let mut label = vec![0; 32_768];
        let len = unsafe { GetMenuStringW(editor.recent_menu, id, label.as_mut_ptr(), 32_768, 0) };
        assert_eq!(
            String::from_utf16_lossy(&label[..len as usize]),
            first.to_string_lossy().replace('&', "&&")
        );
        editor.controls(u16::try_from(id).unwrap()).unwrap();
        assert_eq!(editor.path.as_ref(), Some(&first));
        assert_eq!(edit_text(editor.source, MAX_SOURCE).unwrap(), "HALT");
        let reopened = RecentFiles::new(Some(history));
        assert_eq!(reopened.paths(), &[first.clone(), second.clone()]);

        std::fs::remove_file(&second).unwrap();
        assert!(editor.controls(FIRST_RECENT + 1).is_err());
        assert_eq!(editor.path.as_ref(), Some(&first));
        assert_eq!(editor.recent.paths(), reopened.paths());
        unsafe { win::DestroyWindow(window) };
        std::fs::remove_dir_all(dir).unwrap();
    }
}
