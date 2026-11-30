use crate::{
    language::{self, MAX_SOURCE, Result},
    protocol::Request,
    recorder,
    vm::Control,
    win::{self, Handle, Msg, Rect},
};
use std::{
    cell::RefCell,
    collections::VecDeque,
    io::{BufRead, BufReader, Write},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, Stdio},
    ptr,
    sync::mpsc::{self, Receiver, TryRecvError},
    time::{Duration, Instant},
};

const WS_VISIBLE: u32 = 0x10000000;
const WS_CHILD: u32 = 0x40000000;
const WS_TABSTOP: u32 = 0x00010000;
const WS_BORDER: u32 = 0x00800000;
const WS_VSCROLL: u32 = 0x00200000;
const WS_HSCROLL: u32 = 0x00100000;
const WS_OVERLAPPED: u32 = 0x00cf0000;
const EM_REPLACESEL: u32 = 0x00c2;
const EM_SETREADONLY: u32 = 0x00cf;
const EM_SETSEL: u32 = 0x00b1;
const EM_EMPTYUNDOBUFFER: u32 = 0x00cd;
const WM_SETFONT: u32 = 0x0030;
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
const SOURCE: u16 = 130;
const TICK: usize = 1;

#[link(name = "user32")]
unsafe extern "system" {
    fn AllowSetForegroundWindow(pid: u32) -> i32;
    fn GetCursorInfo(info: *mut CursorInfo) -> i32;
    fn CheckMenuItem(menu: Handle, id: u32, flags: u32) -> u32;
    fn GetMenu(hwnd: Handle) -> Handle;
    fn MessageBeep(kind: u32) -> i32;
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
        return Err("Текст превышает допустимый размер.".into());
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
fn register(name: &str, procedure: win::WndProc, color: Handle) -> Result<()> {
    let w = win::wide(name);
    let wc = win::WndClass {
        style: 0,
        procedure,
        class_extra: 0,
        window_extra: 0,
        module: module(),
        icon: unsafe { win::LoadIconW(0, 32512 as *const u16) },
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
fn top_window(
    class: &str,
    title: &str,
    owner: Handle,
    w: i32,
    h: i32,
    style: u32,
) -> Result<Handle> {
    let area = win::desktop_area();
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
    Ok(hwnd)
}
fn error(h: Handle, msg: &str) {
    win::box_message(h, msg, "CmsDesk", 0x10);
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
    let filter = win::wide(
        "Сценарии Clickermann (*.cms)\0*.cms\0Текстовые файлы (*.txt)\0*.txt\0Все файлы\0*.*\0",
    );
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
            return Err(format!("Диалог файлов: {code:#x}."));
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
    deadline: Option<Instant>,
    stop_sent: bool,
    error: bool,
}
impl Job {
    fn new(request: Request) -> Result<Self> {
        let mut child = Command::new(std::env::current_exe().map_err(|e| e.to_string())?)
            .arg("--worker")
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
            paused: false,
            deadline: None,
            stop_sent: false,
            error: false,
        })
    }
    fn command(&mut self, line: &[u8]) {
        if let Some(w) = &mut self.stdin {
            let _ = w.write_all(line);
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

struct Editor {
    hwnd: Handle,
    source: Handle,
    log: Handle,
    status: Handle,
    toolbar: Vec<(Handle, i32)>,
    run: Handle,
    check: Handle,
    pause: Handle,
    stop: Handle,
    record: Handle,
    count: Handle,
    delay: Handle,
    interval: Handle,
    path: Option<PathBuf>,
    title: String,
    arguments: String,
    dirty: bool,
    opening: bool,
    close_after_stop: bool,
    job: Option<Job>,
    recording: bool,
    record_move: bool,
    target: (Handle, u32),
    show_log: bool,
    pin: bool,
    lines: VecDeque<String>,
    find: String,
}
thread_local! {static EDITOR:RefCell<Option<Editor>>=const{RefCell::new(None)};}

impl Editor {
    fn new(hwnd: Handle, arguments: String) -> Result<Self> {
        let mut toolbar = Vec::new();
        let mut button = |label, w, id| -> Result<Handle> {
            let h = child(hwnd, "BUTTON", label, WS_TABSTOP, id)?;
            toolbar.push((h, w));
            Ok(h)
        };
        let run = button("Запустить", 90, RUN)?;
        let pause = button("Пауза", 90, PAUSE)?;
        let stop = button("Стоп", 58, STOP)?;
        let record = button("Запись", 83, RECORD)?;
        let check = button("Проверить", 94, CHECK)?;
        let mut field = |label, default, label_width| -> Result<Handle> {
            toolbar.push((child(hwnd, "STATIC", label, 0x200, 0)?, label_width));
            let e = child(hwnd, "EDIT", default, WS_BORDER | WS_TABSTOP | 0x2000, 0)?;
            send(e, 0x00c5, 7, 0);
            toolbar.push((e, 56));
            Ok(e)
        };
        let count = field("Повторы", "1", 65)?;
        let delay = field("Старт, с", "0", 58)?;
        let interval = field("Интервал, с", "0", 78)?;
        let source = child(
            hwnd,
            "RICHEDIT50W",
            "",
            WS_TABSTOP | WS_BORDER | WS_VSCROLL | WS_HSCROLL | 4 | 0x40 | 0x80 | 0x1000,
            SOURCE,
        )?;
        font(source, true);
        send(source, 0x0435, 0, MAX_SOURCE as isize);
        send(source, 0x0445, 0, 1);
        let log = child(
            hwnd,
            "EDIT",
            "",
            WS_BORDER | WS_VSCROLL | WS_HSCROLL | 4 | 0x40 | 0x80 | 0x800,
            0,
        )?;
        font(log, true);
        let status = child(hwnd, "STATIC", "Готово", 0x80, 0)?;
        let menu = unsafe { win::CreateMenu() };
        menu_group(
            menu,
            "Файл",
            &[
                ("Новый\tCtrl+N", NEW),
                ("Открыть…\tCtrl+O", OPEN),
                ("Сохранить\tCtrl+S", SAVE),
                ("Сохранить как…", SAVE_AS),
                ("Выход", EXIT),
            ],
        )?;
        menu_group(
            menu,
            "Правка",
            &[
                ("Поиск…\tCtrl+F", SEARCH),
                ("Вставить координаты\tCtrl+Shift+Q", COORDS),
                ("Вставить шаблон…", TEMPLATES),
            ],
        )?;
        menu_group(
            menu,
            "Окна",
            &[
                ("Менеджер окон…", WINDOWS),
                ("Положение и размер выбранного окна…", GEOMETRY),
                ("Поверх остальных окон", TOP),
            ],
        )?;
        menu_group(
            menu,
            "Журнал",
            &[("Очистить", CLEAR), ("Сохранить…", LOG_SAVE)],
        )?;
        menu_group(
            menu,
            "Настройки",
            &[("Записывать перемещения курсора", RECORD_MOVE)],
        )?;
        crate::catalog::add_to(menu)?;
        win::require(unsafe { win::SetMenu(hwnd, menu) } != 0, "SetMenu")?;
        let e = Self {
            hwnd,
            source,
            log,
            status,
            toolbar,
            run,
            check,
            pause,
            stop,
            record,
            count,
            delay,
            interval,
            path: None,
            title: String::new(),
            arguments,
            dirty: false,
            opening: false,
            close_after_stop: false,
            job: None,
            recording: false,
            record_move: false,
            target: (0, 0),
            show_log: true,
            pin: false,
            lines: VecDeque::new(),
            find: String::new(),
        };
        e.update_controls();
        e.layout();
        Ok(e)
    }
    fn status(&self, text: &str) {
        set_text(self.status, text);
    }
    fn caption(&self) {
        let base = self
            .path
            .as_deref()
            .and_then(Path::file_name)
            .map(|v| v.to_string_lossy())
            .unwrap_or("Новый сценарий".into());
        let name = if self.title.is_empty() {
            base.as_ref()
        } else {
            self.title.as_str()
        };
        set_text(
            self.hwnd,
            &format!("{}{name} — CmsDesk", if self.dirty { "* " } else { "" }),
        );
    }
    fn layout(&self) {
        let Ok(r) = win::rect(self.hwnd, true) else {
            return;
        };
        let dpi = unsafe { win::GetDpiForWindow(self.hwnd) }.max(96) as i32;
        let d = |x: i32| x * dpi / 96;
        let mut x = d(8);
        let mut y = d(8);
        for (h, w) in &self.toolbar {
            let w = d(*w);
            if x + w > r.right - d(6) && x > d(8) {
                x = d(8);
                y += d(32);
            }
            position(*h, x, y, w, d(27));
            x += w + d(4);
        }
        let top = y + d(35);
        let bottom = r.bottom - d(28);
        let room = (bottom - top).max(0);
        let log_h = if self.show_log {
            (room / 4).max(d(75)).min(room / 2)
        } else {
            0
        };
        position(self.source, d(8), top, r.right - d(16), room - log_h - d(5));
        if log_h > 0 {
            position(self.log, d(8), bottom - log_h, r.right - d(16), log_h);
        }
        unsafe {
            win::ShowWindow(self.log, if self.show_log { 5 } else { 0 });
        }
        position(self.status, d(8), bottom + d(5), r.right - d(16), d(21));
    }
    fn set_source(&mut self, path: Option<PathBuf>, text: &str) {
        self.opening = true;
        set_text(self.source, text);
        send(self.source, EM_EMPTYUNDOBUFFER, 0, 0);
        self.path = path;
        self.dirty = false;
        self.title.clear();
        self.opening = false;
        self.caption();
    }
    fn load(&mut self, path: PathBuf) -> Result<()> {
        let path = std::path::absolute(path).map_err(|e| e.to_string())?;
        let text = language::read_text(&path)?;
        self.set_source(Some(path), &text);
        Ok(())
    }
    fn save(&mut self, as_copy: bool) -> Result<bool> {
        let path = if as_copy || self.path.is_none() {
            file_dialog(self.hwnd, true, self.path.as_deref())?
        } else {
            self.path.clone()
        };
        let Some(path) = path else {
            return Ok(false);
        };
        let text = edit_text(self.source, MAX_SOURCE)?;
        win::save_file(&path, text.as_bytes())?;
        self.path = Some(path);
        self.dirty = false;
        self.caption();
        self.status("Сценарий сохранён.");
        Ok(true)
    }
    fn allow_replace(&mut self) -> Result<bool> {
        if self.job.is_some() || self.recording {
            return Ok(false);
        }
        if !self.dirty {
            return Ok(true);
        }
        match win::box_message(self.hwnd, "Сохранить изменения сценария?", "CmsDesk", 0x23)
        {
            6 => self.save(false),
            7 => Ok(true),
            _ => Ok(false),
        }
    }
    fn update_controls(&self) {
        let idle = self.job.is_none() && !self.recording;
        unsafe {
            win::EnableWindow(self.run, i32::from(idle));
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
            win::EnableWindow(self.record, i32::from(self.job.is_none()));
        }
        set_text(
            self.pause,
            if self.job.as_ref().is_some_and(|j| j.paused) {
                "Продолжить"
            } else {
                "Пауза"
            },
        );
        set_text(
            self.record,
            if self.recording {
                "Завершить"
            } else {
                "Запись"
            },
        );
        send(self.source, EM_SETREADONLY, usize::from(!idle), 0);
    }
    fn start_job(&mut self, check: bool, autorun: bool) -> Result<()> {
        if self.job.is_some() || self.recording {
            return Ok(());
        }
        let source = edit_text(self.source, MAX_SOURCE)?;
        if source.len() > MAX_SOURCE {
            return Err("Сценарий превышает 4 МиБ.".into());
        }
        let (target, pid) = self.target;
        let option = |h, max| -> Result<u32> {
            let v = edit_text(h, 7)?
                .trim()
                .parse::<u32>()
                .map_err(|_| "Введите целое неотрицательное число.")?;
            if v > max {
                return Err("Значение вне диапазона.".into());
            }
            Ok(v)
        };
        let path = match &self.path {
            Some(p) => p.clone(),
            None => std::env::current_dir()
                .map_err(|e| e.to_string())?
                .join("script.cms"),
        };
        self.job = Some(Job::new(Request {
            source,
            path,
            arguments: self.arguments.clone(),
            owner: self.hwnd,
            target,
            pid,
            repeats: option(self.count, 999999)?,
            delay: option(self.delay, 86400)? * 1000,
            interval: option(self.interval, 86400)? * 1000,
            check,
            autorun,
        })?);
        crate::messages::set_active(!check);
        self.update_controls();
        self.status(if check {
            "Проверка…"
        } else {
            "Запуск…"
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
        }
        self.status("Запись завершена.");
        unsafe {
            win::KillTimer(self.hwnd, TICK);
        }
    }
    fn refresh_log(&self) {
        let text = self
            .lines
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join("\r\n");
        set_text(self.log, &text);
        send(self.log, EM_SETSEL, usize::MAX, 0);
        send(self.log, 0x00b7, 0, 0);
    }
    fn append_log(&mut self, line: String) {
        self.lines.push_back(line);
        while self.lines.len() > 400 {
            self.lines.pop_front();
        }
    }
    fn tick(&mut self) {
        if self.recording && recorder::full() {
            self.finish_recording();
            self.status("Запись достигла предела. Действия добавлены в сценарий.");
        }
        let Some(mut job) = self.job.take() else {
            return;
        };
        let mut ready = false;
        if job.stdin.is_none() {
            match job.request.try_recv() {
                Ok(Ok(w)) => {
                    job.stdin = Some(w);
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
            self.status("Исполнитель остановлен принудительно.");
            job.error = true;
        }
        let mut changed = false;
        let omitted = job.overflow.swap(0, std::sync::atomic::Ordering::Relaxed);
        if omitted > 0 {
            self.append_log(format!("Сообщений сверх лимита журнала: {omitted}."));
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
                        self.append_log(value.into());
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
            crate::messages::set_active(false);
            if !exit.success() && !job.error {
                self.status(&format!("Исполнитель завершился с кодом {exit}."));
            }
            unsafe {
                win::KillTimer(self.hwnd, TICK);
            }
            self.update_controls();
            if std::mem::take(&mut self.close_after_stop) {
                unsafe {
                    win::PostMessageW(self.hwnd, 0x10, 0, 0);
                }
            }
            return;
        }
        self.job = Some(job);
        if ready {
            self.update_controls();
        }
    }
    fn controls(&mut self, id: u16) -> Result<()> {
        if let Some(entry) = crate::catalog::entry(id) {
            return self.insert_command(entry);
        }
        match id {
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
            SAVE | SAVE_AS => {
                self.save(id == SAVE_AS)?;
            }
            EXIT => unsafe {
                win::PostMessageW(self.hwnd, 0x10, 0, 0);
            },
            RUN | CHECK => self.start_job(id == CHECK, false)?,
            STOP => {
                if self.recording {
                    self.finish_recording();
                }
                if let Some(job) = &mut self.job {
                    job.stop();
                    self.status("Остановка…");
                    self.update_controls();
                }
            }
            PAUSE => {
                if let Some(job) = &mut self.job {
                    job.paused = !job.paused;
                    job.command(if job.paused { b"pause\n" } else { b"resume\n" });
                    let paused = job.paused;
                    self.update_controls();
                    self.status(if paused {
                        "Пауза"
                    } else {
                        "Выполняется"
                    });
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
                    self.status("Идёт запись. Ctrl+Alt+F8 — завершить.");
                    unsafe {
                        win::SetTimer(self.hwnd, TICK, 120, ptr::null());
                    }
                }
            }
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
            WINDOWS => {
                if self.job.is_some() || self.recording {
                    return Ok(());
                }
                let list = crate::desktop::windows();
                let choices = std::iter::once("Рабочий стол".to_owned())
                    .chain(
                        list.iter()
                            .map(|(h, pid, title)| format!("{title}  [{h}, PID {pid}]")),
                    )
                    .collect::<Vec<_>>();
                if let Some(selection) = dialog(
                    self.hwnd,
                    "Привязка к окну",
                    "Куда отправлять мышь и клавиатуру?",
                    Input::Choices(&choices),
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
                    self.status(&format!("Ввод: {}", choices[i]));
                }
            }
            GEOMETRY => {
                if self.job.is_some() || self.recording {
                    return Ok(());
                }
                let (target, pid) = self.target;
                if target == 0 || win::pid(target).0 != pid {
                    return Err("Выберите открытое окно в менеджере окон.".into());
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
                    "Положение и размер",
                    "X, Y, ширина и высота через запятую",
                    Input::Text(&initial),
                    0,
                    None,
                )? {
                    let numbers = input
                        .split(',')
                        .map(|n| n.trim().parse::<i32>())
                        .collect::<std::result::Result<Vec<_>, _>>();
                    let numbers =
                        numbers.map_err(|_| "Введите четыре целых числа через запятую.")?;
                    let [x, y, width, height] = numbers.as_slice() else {
                        return Err("Введите четыре целых числа через запятую.".into());
                    };
                    if *width <= 0 || *height <= 0 {
                        return Err("Ширина и высота должны быть положительными.".into());
                    }
                    if win::pid(target).0 != pid {
                        return Err("Выбранное окно закрыто.".into());
                    }
                    win::require(
                        unsafe { win::SetWindowPos(target, 0, *x, *y, *width, *height, 0x14) } != 0,
                        "SetWindowPos",
                    )?;
                    self.status("Положение и размер применены.");
                }
            }
            TEMPLATES => {
                if self.job.is_some() || self.recording {
                    return Ok(());
                }
                let items = crate::templates::ITEMS;
                let choices: Vec<_> = items.iter().map(|(name, _)| (*name).to_owned()).collect();
                let Some(index) = dialog(
                    self.hwnd,
                    "Шаблоны CMS",
                    "Выберите сценарий для вставки",
                    Input::Choices(&choices),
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
                        "Координаты окна",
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
            SEARCH => {
                if let Some(s) = dialog(
                    self.hwnd,
                    "Поиск",
                    "Текст для поиска",
                    Input::Text(&self.find),
                    0,
                    None,
                )? {
                    self.find = s;
                    if !self.find.is_empty() {
                        let text = edit_text(self.source, MAX_SOURCE)?;
                        let selection = send(self.source, 0x00b0, 0, 0) as u32;
                        let from = if selection == u32::MAX {
                            0
                        } else {
                            (selection >> 16) as usize
                        };
                        let utf: Vec<u16> = text.encode_utf16().collect();
                        let needle: Vec<u16> = self.find.encode_utf16().collect();
                        let at = utf
                            .windows(needle.len())
                            .enumerate()
                            .filter(|(_, s)| *s == needle)
                            .map(|(i, _)| i)
                            .min_by_key(|i| (*i < from, *i));
                        if let Some(i) = at {
                            send(self.source, EM_SETSEL, i, (i + needle.len()) as isize);
                            send(self.source, 0x00b7, 0, 0);
                            unsafe {
                                win::SetFocus(self.source);
                            }
                        } else {
                            self.status("Текст не найден.");
                        }
                    }
                }
            }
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
        if let Some(code) = entry.code {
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
    fn close(&mut self) -> Result<()> {
        if let Some(job) = &mut self.job {
            self.close_after_stop = true;
            job.stop();
            return Ok(());
        }
        if self.recording {
            self.finish_recording();
        }
        if self.allow_replace()? {
            unsafe {
                win::DestroyWindow(self.hwnd);
            }
        }
        Ok(())
    }
}
fn menu_group(menu: Handle, name: &str, items: &[(&str, u16)]) -> Result<()> {
    let sub = unsafe { win::CreatePopupMenu() };
    win::require(sub != 0, "CreatePopupMenu")?;
    for &(title, id) in items {
        win::require(
            unsafe { win::AppendMenuW(sub, 0, usize::from(id), win::wide(title).as_ptr()) } != 0,
            "AppendMenuW",
        )?;
    }
    win::require(
        unsafe { win::AppendMenuW(menu, 0x10, sub as usize, win::wide(name).as_ptr()) } != 0,
        "AppendMenuW",
    )
}
unsafe extern "system" fn main_proc(hwnd: Handle, message: u32, w: usize, l: isize) -> isize {
    if let Some(result) = crate::messages::handle(message, w, l) {
        return result;
    }
    if message == 2 {
        unsafe {
            win::UnregisterHotKey(hwnd, 1);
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
            5 => {
                e.layout();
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
                }
                Ok(())
            }
            0x111 => e.controls(id),
            0x007b if w as Handle == e.source && e.job.is_none() && !e.recording => {
                e.show_command_catalog(l)
            }
            0x113 if w == TICK => {
                e.tick();
                Ok(())
            }
            0x312 if w == 1 => e.controls(STOP),
            0x10 => e.close(),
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
    register("CmsDeskEditor", main_proc, 16)?;
    let hwnd = top_window("CmsDeskEditor", "CmsDesk", 0, 980, 650, WS_OVERLAPPED)?;
    let mut editor = Editor::new(hwnd, args)?;
    editor.caption();
    let hotkey = unsafe { win::RegisterHotKey(hwnd, 1, 0x4003, 0x77) } != 0;
    if !hotkey {
        editor.status("Ctrl+Alt+F8 занято. Для остановки используйте кнопку «Стоп».");
    }
    if let Some(path) = path {
        match editor.load(path) {
            Ok(()) => editor.start_job(false, true)?,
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
        if message.message == 0x100 {
            let key = message.w;
            let ctrl = unsafe { win::GetAsyncKeyState(17) } < 0;
            let shift = unsafe { win::GetAsyncKeyState(16) } < 0;
            let command = match (key, ctrl, shift) {
                (0x74, false, false) => RUN,
                (0x74, false, true) => STOP,
                (0x53, true, false) => SAVE,
                (0x53, true, true) => SAVE_AS,
                (0x4f, true, false) => OPEN,
                (0x4e, true, false) => NEW,
                (0x46, true, false) => SEARCH,
                (0x51, true, true) => COORDS,
                _ => 0,
            };
            if command != 0 {
                send(hwnd, 0x111, usize::from(command), 0);
                continue;
            }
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
    Choices(&'a [String]),
}
struct Dialog {
    handle: Handle,
    input: Handle,
    choices: bool,
    initial: String,
    timeout: u32,
    started: Instant,
    result: Option<String>,
    done: bool,
}
thread_local! {static DIALOG:RefCell<Option<Dialog>>=const{RefCell::new(None)};}
unsafe extern "system" fn dialog_proc(hwnd: Handle, msg: u32, w: usize, l: isize) -> isize {
    let used = DIALOG.with(|cell| {
        let Ok(mut a) = cell.try_borrow_mut() else {
            return false;
        };
        let Some(d) = a.as_mut().filter(|d| d.handle == hwnd) else {
            return false;
        };
        match msg {
            0x111 if w as u16 == 1 || (w as u16 == 3 && w >> 16 == 2 && d.choices) => {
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
                d.done = true;
                true
            }
            0x113 => {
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
    register("CmsDeskDialog", dialog_proc, 16)?;
    let choices = matches!(input, Input::Choices(_));
    let window = top_window(
        "CmsDeskDialog",
        title,
        parent,
        560,
        if choices { 330 } else { 172 },
        0x00c80000,
    )?;
    let execute = (|| -> Result<Option<String>> {
        let area = win::rect(window, true)?;
        let label = child(window, "STATIC", prompt, 0, 0)?;
        position(label, 12, 10, area.width() - 24, 42);
        let input_ctl = match input {
            Input::Text(value) => {
                let h = child(window, "EDIT", value, WS_BORDER | WS_TABSTOP | 0x80, 3)?;
                send(h, 0x00c5, MAX_SOURCE, 0);
                send(h, EM_SETSEL, 0, -1);
                h
            }
            Input::Choices(values) => {
                let h = child(
                    window,
                    "LISTBOX",
                    "",
                    WS_BORDER | WS_TABSTOP | WS_VSCROLL | 0x101,
                    3,
                )?;
                for value in values {
                    send(h, 0x180, 0, win::wide(value).as_ptr() as isize);
                }
                send(h, 0x186, 0, 0);
                h
            }
        };
        position(
            input_ctl,
            12,
            56,
            area.width() - 24,
            if choices { area.height() - 106 } else { 25 },
        );
        let ok = child(window, "BUTTON", "ОК", WS_TABSTOP | 1, 1)?;
        position(ok, area.width() - 193, area.height() - 38, 83, 26);
        let cancel = child(window, "BUTTON", "Отмена", WS_TABSTOP, 2)?;
        position(cancel, area.width() - 100, area.height() - 38, 88, 26);
        let initial = if let Input::Text(v) = input {
            v.to_owned()
        } else {
            String::new()
        };
        DIALOG.set(Some(Dialog {
            handle: window,
            input: input_ctl,
            choices,
            initial,
            timeout,
            started: Instant::now(),
            result: None,
            done: false,
        }));
        unsafe {
            if parent != 0 {
                win::EnableWindow(parent, 0);
            }
            win::ShowWindow(window, 5);
            win::SetFocus(input_ctl);
            if timeout > 0 || control.is_some() {
                win::SetTimer(window, 1, 50, ptr::null());
            }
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
            if msg.message == 0x100 && matches!(msg.w, 13 | 27) {
                send(window, 0x111, if msg.w == 13 { 1 } else { 2 }, 0);
                continue;
            }
            if unsafe { win::IsDialogMessageW(window, &mut msg) } == 0 {
                unsafe {
                    win::TranslateMessage(&msg);
                    win::DispatchMessageW(&msg);
                }
            }
        }
        Ok(DIALOG.take().and_then(|d| d.result))
    })();
    unsafe {
        if parent != 0 {
            win::EnableWindow(parent, 1);
            win::SetForegroundWindow(parent);
        }
        win::DestroyWindow(window);
    }
    if control.is_some_and(Control::stopped) {
        Err("Остановлено.".into())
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
        "Ввод",
        prompt,
        Input::Text(initial),
        timeout,
        Some(control),
    )?
    .unwrap_or_default())
}
pub fn script_choice(prompt: &str, items: &[String], control: &Control) -> Result<i32> {
    Ok(
        dialog(0, "Выбор", prompt, Input::Choices(items), 0, Some(control))?
            .and_then(|s| s.parse::<i32>().ok())
            .map_or(0, |x| x + 1),
    )
}
