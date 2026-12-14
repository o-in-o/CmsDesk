#![allow(non_snake_case)]
mod crypto;
mod files;
pub mod registry;
mod system;
mod text;
mod window;
pub use crypto::{md5, sha256};
pub use files::{find_files, save_file};
pub use system::{cursor_kind, visible_windows, windows_version};
pub use text::decode_1251;
pub use window::{
    activate_console, box_message, control_text, desktop_area, rect, set_control_text, title,
};

use crate::language::Result;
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
