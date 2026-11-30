#![allow(non_snake_case)]
use crate::language::{MAX_TEXT, Result};
use crate::localization::text;
use std::{ffi::c_void, os::windows::ffi::OsStrExt, path::Path, ptr};

pub type Handle = isize;
pub type WndProc = unsafe extern "system" fn(Handle, u32, usize, isize) -> isize;
pub type HookProc = unsafe extern "system" fn(i32, usize, isize) -> isize;
#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}
impl Rect {
    pub fn width(self) -> i32 {
        self.right - self.left
    }
    pub fn height(self) -> i32 {
        self.bottom - self.top
    }
}
#[repr(C)]
#[derive(Default)]
pub struct Msg {
    pub hwnd: Handle,
    pub message: u32,
    pub w: usize,
    pub l: isize,
    pub time: u32,
    pub pt: Point,
    pub private: u32,
}
#[repr(C)]
pub struct WndClass {
    pub style: u32,
    pub procedure: WndProc,
    pub class_extra: i32,
    pub window_extra: i32,
    pub module: Handle,
    pub icon: Handle,
    pub cursor: Handle,
    pub background: Handle,
    pub menu: *const u16,
    pub name: *const u16,
}
#[repr(C)]
#[derive(Default)]
pub struct SystemTime {
    pub year: u16,
    pub month: u16,
    pub weekday: u16,
    pub day: u16,
    pub hour: u16,
    pub minute: u16,
    pub second: u16,
    pub ms: u16,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MouseInput {
    pub x: i32,
    pub y: i32,
    pub data: u32,
    pub flags: u32,
    pub time: u32,
    pub extra: usize,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyInput {
    pub vk: u16,
    pub scan: u16,
    pub flags: u32,
    pub time: u32,
    pub extra: usize,
}
#[repr(C)]
pub union InputData {
    pub mouse: MouseInput,
    pub key: KeyInput,
}
#[repr(C)]
pub struct Input {
    pub kind: u32,
    pub data: InputData,
}
#[repr(C)]
#[derive(Default)]
pub struct BitmapInfo {
    pub size: u32,
    pub width: i32,
    pub height: i32,
    pub planes: u16,
    pub bits: u16,
    pub compression: u32,
    pub image_size: u32,
    pub x_ppm: i32,
    pub y_ppm: i32,
    pub colors: u32,
    pub important: u32,
}
#[repr(C)]
#[derive(Default)]
pub struct FileDialog {
    pub size: u32,
    pub owner: Handle,
    pub instance: Handle,
    pub filter: *const u16,
    pub custom: *mut u16,
    pub custom_len: u32,
    pub index: u32,
    pub file: *mut u16,
    pub max_file: u32,
    pub title_file: *mut u16,
    pub max_title_file: u32,
    pub initial_dir: *const u16,
    pub title: *const u16,
    pub flags: u32,
    pub name_offset: u16,
    pub ext_offset: u16,
    pub default_ext: *const u16,
    pub user_data: isize,
    pub hook: Option<WndProc>,
    pub template: *const u16,
    pub reserved: *mut c_void,
    pub reserved_int: u32,
    pub flags_ex: u32,
}
#[repr(C)]
pub struct MouseHook {
    pub point: Point,
    pub data: u32,
    pub flags: u32,
    pub time: u32,
    pub extra: usize,
}
#[repr(C)]
pub struct KeyHook {
    pub vk: u32,
    pub scan: u32,
    pub flags: u32,
    pub time: u32,
    pub extra: usize,
}

#[link(name = "user32")]
unsafe extern "system" {
    pub fn GetCursorPos(p: *mut Point) -> i32;
    pub fn SetCursorPos(x: i32, y: i32) -> i32;
    pub fn GetAsyncKeyState(key: i32) -> i16;
    pub fn GetKeyState(key: i32) -> i16;
    pub fn GetSystemMetrics(index: i32) -> i32;
    pub fn SendInput(count: u32, events: *const Input, size: i32) -> u32;
    pub fn IsWindow(hwnd: Handle) -> i32;
    pub fn IsWindowVisible(hwnd: Handle) -> i32;
    pub fn IsIconic(hwnd: Handle) -> i32;
    pub fn GetForegroundWindow() -> Handle;
    pub fn GetWindowThreadProcessId(hwnd: Handle, pid: *mut u32) -> u32;
    pub fn GetClientRect(hwnd: Handle, rect: *mut Rect) -> i32;
    pub fn GetWindowRect(hwnd: Handle, rect: *mut Rect) -> i32;
    pub fn EnumWindows(
        callback: unsafe extern "system" fn(Handle, isize) -> i32,
        param: isize,
    ) -> i32;
    pub fn WindowFromPoint(p: Point) -> Handle;
    pub fn GetWindowTextW(hwnd: Handle, text: *mut u16, len: i32) -> i32;
    pub fn GetWindowTextLengthW(hwnd: Handle) -> i32;
    pub fn SetWindowTextW(hwnd: Handle, text: *const u16) -> i32;
    pub fn SetForegroundWindow(hwnd: Handle) -> i32;
    pub fn ShowWindow(hwnd: Handle, how: i32) -> i32;
    pub fn ShowWindowAsync(hwnd: Handle, how: i32) -> i32;
    pub fn SetWindowPos(
        hwnd: Handle,
        after: Handle,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        flags: u32,
    ) -> i32;
    pub fn PostMessageW(hwnd: Handle, msg: u32, w: usize, l: isize) -> i32;
    pub fn GetDlgCtrlID(hwnd: Handle) -> i32;
    pub fn SendMessageW(hwnd: Handle, msg: u32, w: usize, l: isize) -> isize;
    pub fn SendMessageTimeoutW(
        hwnd: Handle,
        msg: u32,
        w: usize,
        l: isize,
        flags: u32,
        ms: u32,
        result: *mut usize,
    ) -> isize;
    pub fn GetKeyboardLayout(thread: u32) -> Handle;
    pub fn LoadKeyboardLayoutW(id: *const u16, flags: u32) -> Handle;
    pub fn MapVirtualKeyW(key: u32, map: u32) -> u32;
    pub fn ScreenToClient(hwnd: Handle, p: *mut Point) -> i32;
    pub fn ClientToScreen(hwnd: Handle, p: *mut Point) -> i32;
    pub fn GetDC(hwnd: Handle) -> Handle;
    pub fn ReleaseDC(hwnd: Handle, dc: Handle) -> i32;
    pub fn PrintWindow(hwnd: Handle, dc: Handle, flags: u32) -> i32;
    pub fn SetProcessDpiAwarenessContext(ctx: isize) -> i32;
    pub fn GetDpiForWindow(hwnd: Handle) -> u32;
    pub fn RegisterClassW(class: *const WndClass) -> u16;
    pub fn CreateWindowExW(
        ex: u32,
        class: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: Handle,
        menu: Handle,
        module: Handle,
        data: *mut c_void,
    ) -> Handle;
    pub fn DefWindowProcW(hwnd: Handle, message: u32, w: usize, l: isize) -> isize;
    pub fn DestroyWindow(hwnd: Handle) -> i32;
    pub fn PostQuitMessage(code: i32);
    pub fn GetMessageW(msg: *mut Msg, hwnd: Handle, low: u32, high: u32) -> i32;
    #[cfg(test)]
    pub fn PeekMessageW(msg: *mut Msg, hwnd: Handle, low: u32, high: u32, remove: u32) -> i32;
    pub fn TranslateMessage(msg: *const Msg) -> i32;
    pub fn DispatchMessageW(msg: *const Msg) -> isize;
    pub fn IsDialogMessageW(hwnd: Handle, msg: *mut Msg) -> i32;
    pub fn MoveWindow(hwnd: Handle, x: i32, y: i32, w: i32, h: i32, repaint: i32) -> i32;
    pub fn SetFocus(hwnd: Handle) -> Handle;
    pub fn EnableWindow(hwnd: Handle, enable: i32) -> i32;
    pub fn LoadCursorW(instance: Handle, name: *const u16) -> Handle;
    pub fn LoadIconW(instance: Handle, name: *const u16) -> Handle;
    pub fn LoadImageW(
        instance: Handle,
        name: *const u16,
        kind: u32,
        width: i32,
        height: i32,
        flags: u32,
    ) -> Handle;
    pub fn MessageBoxW(hwnd: Handle, text: *const u16, title: *const u16, flags: u32) -> i32;
    pub fn RegisterHotKey(hwnd: Handle, id: i32, mods: u32, vk: u32) -> i32;
    pub fn UnregisterHotKey(hwnd: Handle, id: i32) -> i32;
    pub fn SetTimer(hwnd: Handle, id: usize, ms: u32, cb: *const c_void) -> usize;
    pub fn KillTimer(hwnd: Handle, id: usize) -> i32;
    pub fn CreateMenu() -> Handle;
    pub fn CreatePopupMenu() -> Handle;
    pub fn AppendMenuW(menu: Handle, flags: u32, id: usize, name: *const u16) -> i32;
    pub fn SetMenu(hwnd: Handle, menu: Handle) -> i32;
    pub fn OpenClipboard(owner: Handle) -> i32;
    pub fn CloseClipboard() -> i32;
    pub fn GetClipboardData(format: u32) -> Handle;
    pub fn EmptyClipboard() -> i32;
    pub fn SetClipboardData(format: u32, mem: Handle) -> Handle;
    pub fn SetWindowsHookExW(kind: i32, cb: HookProc, module: Handle, thread: u32) -> Handle;
    pub fn UnhookWindowsHookEx(hook: Handle) -> i32;
    pub fn CallNextHookEx(hook: Handle, code: i32, w: usize, l: isize) -> isize;
}
#[link(name = "kernel32")]
unsafe extern "system" {
    pub fn GetModuleHandleW(name: *const u16) -> Handle;
    fn GetCurrentThreadId() -> u32;
    pub fn LoadLibraryExW(name: *const u16, reserved: Handle, flags: u32) -> Handle;
    pub fn GetTickCount64() -> u64;
    pub fn GetLocalTime(t: *mut SystemTime);
    pub fn GetStdHandle(which: u32) -> Handle;
    pub fn AttachConsole(pid: u32) -> i32;
    pub fn MoveFileExW(from: *const u16, to: *const u16, flags: u32) -> i32;
    pub fn MultiByteToWideChar(
        cp: u32,
        flags: u32,
        src: *const u8,
        len: i32,
        dst: *mut u16,
        capacity: i32,
    ) -> i32;
    pub fn GlobalAlloc(flags: u32, bytes: usize) -> Handle;
    pub fn GlobalLock(mem: Handle) -> *mut c_void;
    pub fn GlobalUnlock(mem: Handle) -> i32;
    pub fn GlobalFree(mem: Handle) -> Handle;
    pub fn GlobalSize(mem: Handle) -> usize;
    pub fn Beep(freq: u32, ms: u32) -> i32;
}
#[link(name = "gdi32")]
unsafe extern "system" {
    pub fn CreateCompatibleDC(dc: Handle) -> Handle;
    pub fn CreateCompatibleBitmap(dc: Handle, w: i32, h: i32) -> Handle;
    pub fn SelectObject(dc: Handle, object: Handle) -> Handle;
    pub fn DeleteObject(object: Handle) -> i32;
    pub fn DeleteDC(dc: Handle) -> i32;
    pub fn BitBlt(
        dst: Handle,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        src: Handle,
        left: i32,
        top: i32,
        rop: u32,
    ) -> i32;
    pub fn GetDIBits(
        dc: Handle,
        bmp: Handle,
        start: u32,
        lines: u32,
        out: *mut c_void,
        info: *mut BitmapInfo,
        usage: u32,
    ) -> i32;
    pub fn GetStockObject(id: i32) -> Handle;
}
#[link(name = "comdlg32")]
unsafe extern "system" {
    pub fn GetOpenFileNameW(dialog: *mut FileDialog) -> i32;
    pub fn GetSaveFileNameW(dialog: *mut FileDialog) -> i32;
    pub fn CommDlgExtendedError() -> u32;
}
#[link(name = "winmm")]
unsafe extern "system" {
    pub fn PlaySoundW(file: *const u16, module: Handle, flags: u32) -> i32;
}
#[link(name = "shell32")]
unsafe extern "system" {
    pub fn ShellExecuteW(
        hwnd: Handle,
        verb: *const u16,
        file: *const u16,
        args: *const u16,
        dir: *const u16,
        show: i32,
    ) -> Handle;
}
#[link(name = "bcrypt")]
unsafe extern "system" {
    fn BCryptOpenAlgorithmProvider(
        out: *mut Handle,
        id: *const u16,
        provider: *const u16,
        flags: u32,
    ) -> i32;
    fn BCryptHash(
        alg: Handle,
        secret: *const u8,
        secret_len: u32,
        bytes: *const u8,
        len: u32,
        out: *mut u8,
        capacity: u32,
    ) -> i32;
    fn BCryptCloseAlgorithmProvider(alg: Handle, flags: u32) -> i32;
}

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
pub fn wide_path(p: &Path) -> Vec<u16> {
    p.as_os_str().encode_wide().chain([0]).collect()
}
pub fn require(ok: bool, name: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(format!("{name}: {}", std::io::Error::last_os_error()))
    }
}
pub fn cursor() -> Result<Point> {
    let mut p = Point::default();
    require(unsafe { GetCursorPos(&mut p) } != 0, "GetCursorPos")?;
    Ok(p)
}
pub fn pid(hwnd: Handle) -> (u32, u32) {
    let mut pid = 0;
    let thread = unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
    (pid, thread)
}
pub fn title(hwnd: Handle) -> String {
    let mut s = [0u16; 4096];
    let n = unsafe { GetWindowTextW(hwnd, s.as_mut_ptr(), s.len() as i32) }.max(0) as usize;
    String::from_utf16_lossy(&s[..n])
}

fn text_message(hwnd: Handle, message: u32, w: usize, l: isize) -> Result<isize> {
    let (process, thread) = pid(hwnd);
    if thread == 0 {
        return Err(text::CONTROL_CLOSED.get().into());
    }
    if process == std::process::id() && thread != unsafe { GetCurrentThreadId() } {
        return Err(text::CONTROL_OTHER_THREAD.get().into());
    }
    let mut result = 0;
    // Windows marshals these system messages across process boundaries.
    if unsafe { SendMessageTimeoutW(hwnd, message, w, l, 0x23, 250, &mut result) } == 0 {
        return Err(text::CONTROL_TIMEOUT.get().into());
    }
    Ok(result as isize)
}

pub fn control_text(hwnd: Handle) -> Result<String> {
    let estimate = text_message(hwnd, 0x000e, 0, 0)?;
    if !(0..=MAX_TEXT as isize).contains(&estimate) {
        return Err(text::CONTROL_TEXT_RANGE.get().into());
    }
    let mut size = (estimate as usize + 2).max(256);
    for _ in 0..2 {
        let mut buffer = vec![0u16; size];
        let copied = text_message(hwnd, 0x000d, size, buffer.as_mut_ptr() as isize)?;
        if copied < 0 || copied as usize >= size {
            return Err(text::CONTROL_TEXT_INVALID.get().into());
        }
        let copied = copied as usize;
        if copied + 1 < size {
            return Ok(String::from_utf16_lossy(&buffer[..copied]));
        }
        if size == MAX_TEXT + 2 {
            return Err(text::CONTROL_TEXT_LIMIT.get().into());
        }
        size = MAX_TEXT + 2;
    }
    Err(text::CONTROL_TEXT_CHANGED.get().into())
}

pub fn set_control_text(hwnd: Handle, text: &str) -> Result<()> {
    if text.contains('\0') {
        return Err(text::CONTROL_TEXT_NUL.get().into());
    }
    let text = wide(text);
    if text_message(hwnd, 0x000c, 0, text.as_ptr() as isize)? <= 0 {
        return Err(text::CONTROL_TEXT_REJECTED.get().into());
    }
    Ok(())
}
pub fn rect(hwnd: Handle, client: bool) -> Result<Rect> {
    let mut r = Rect::default();
    require(
        unsafe {
            if client {
                GetClientRect(hwnd, &mut r)
            } else {
                GetWindowRect(hwnd, &mut r)
            }
        } != 0,
        if client {
            "GetClientRect"
        } else {
            "GetWindowRect"
        },
    )?;
    Ok(r)
}
pub fn desktop_area() -> Rect {
    unsafe {
        let left = GetSystemMetrics(76);
        let top = GetSystemMetrics(77);
        Rect {
            left,
            top,
            right: left + GetSystemMetrics(78),
            bottom: top + GetSystemMetrics(79),
        }
    }
}
pub fn decode_1251(bytes: &[u8]) -> Result<String> {
    let mut decoded = vec![0u16; bytes.len()];
    let n = unsafe {
        MultiByteToWideChar(
            1251,
            0,
            bytes.as_ptr(),
            bytes.len() as i32,
            decoded.as_mut_ptr(),
            decoded.len() as i32,
        )
    };
    require(n > 0, "UTF-8 / Windows-1251")?;
    Ok(String::from_utf16_lossy(&decoded[..n as usize]))
}
pub fn md5(bytes: &[u8]) -> Result<String> {
    hash::<16>("MD5", bytes)
}
pub fn sha256(bytes: &[u8]) -> Result<String> {
    hash::<32>("SHA256", bytes)
}
fn hash<const N: usize>(name: &str, bytes: &[u8]) -> Result<String> {
    let mut algorithm = 0;
    let status =
        unsafe { BCryptOpenAlgorithmProvider(&mut algorithm, wide(name).as_ptr(), ptr::null(), 0) };
    if status < 0 {
        return Err(format!("BCrypt {name}: {status:#x}"));
    }
    let mut hash = [0; N];
    let status = unsafe {
        let s = BCryptHash(
            algorithm,
            ptr::null(),
            0,
            bytes.as_ptr(),
            bytes.len() as u32,
            hash.as_mut_ptr(),
            N as u32,
        );
        BCryptCloseAlgorithmProvider(algorithm, 0);
        s
    };
    if status < 0 {
        return Err(format!("BCryptHash: {status:#x}"));
    }
    Ok(hash.iter().map(|x| format!("{x:02X}")).collect())
}
pub fn save_file(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::{
        fs,
        io::Write,
        sync::atomic::{AtomicU32, Ordering},
    };
    static ID: AtomicU32 = AtomicU32::new(0);
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(format!(
        ".{}.{}.tmp",
        std::process::id(),
        ID.fetch_add(1, Ordering::Relaxed)
    ));
    let temporary = std::path::PathBuf::from(temporary);
    let mut file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&temporary)
        .map_err(|e| e.to_string())?;
    let written = file.write_all(bytes).map_err(|e| e.to_string());
    drop(file);
    let moved = written.and_then(|_| {
        require(
            unsafe { MoveFileExW(wide_path(&temporary).as_ptr(), wide_path(path).as_ptr(), 1) }
                != 0,
            text::SAVE_FILE.get(),
        )
    });
    if moved.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    moved
}
pub fn find_files(mask: &Path, dirs: bool) -> Result<Vec<String>> {
    let Some(pattern) = mask.file_name() else {
        return Err(text::EXPECTED_FILE_PATTERN.get().into());
    };
    let pattern = pattern.to_string_lossy().to_lowercase();
    let dir = mask.parent().unwrap_or_else(|| Path::new("."));
    let mut values = vec![];
    for entry in std::fs::read_dir(dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.file_type().map_err(|e| e.to_string())?.is_dir() == dirs
            && wildcard(
                if pattern == "*.*" { "*" } else { &pattern },
                &name.to_lowercase(),
            )
        {
            if values.len() >= crate::language::MAX_ARRAY {
                return Err(text::TOO_MANY_FILES.get().into());
            }
            values.push(name);
        }
    }
    values.sort();
    Ok(values)
}
fn wildcard(pattern: &str, s: &str) -> bool {
    let pattern: Vec<_> = pattern.chars().collect();
    let s: Vec<_> = s.chars().collect();
    let (mut i, mut j, mut after_star, mut start_match) = (0, 0, None, 0);
    while j < s.len() {
        if pattern.get(i).is_some_and(|&c| c == '?' || c == s[j]) {
            i += 1;
            j += 1;
        } else if pattern.get(i) == Some(&'*') {
            i += 1;
            after_star = Some(i);
            start_match = j;
        } else if let Some(next) = after_star {
            start_match += 1;
            j = start_match;
            i = next;
        } else {
            return false;
        }
    }
    pattern[i..].iter().all(|&c| c == '*')
}
pub fn box_message(owner: Handle, text: &str, caption: &str, flags: u32) -> i32 {
    unsafe { MessageBoxW(owner, wide(text).as_ptr(), wide(caption).as_ptr(), flags) }
}
pub fn activate_console() {
    unsafe {
        if GetStdHandle((-11i32) as u32) == 0 {
            AttachConsole(u32::MAX);
        }
    }
}
