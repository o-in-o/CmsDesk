use crate::{
    ui::{EM_SETSEL, send},
    win::{self, Handle, Rect},
};
use std::{
    collections::HashMap,
    ptr,
    sync::{Mutex, OnceLock},
};

mod controls;
mod dialog;
mod tabs;

pub(crate) use controls::{button, draw_button, field};
pub(crate) use dialog::{draw_choice, paint_window, style_native_dialog, text_height};
pub(crate) use tabs::{TabItem, style_tabs};

pub(super) const CHROME: u32 = 0xf2f5fa;
pub(super) const FRAME: u32 = 0xe7edf5;
pub(super) const SIDEBAR_BG: u32 = 0xf8fafd;
pub(super) const INK: u32 = 0x202b3c;
pub(super) const MUTED: u32 = 0x506079;
pub(super) const BORDER: u32 = 0xd7e0ed;
pub(super) const ACCENT: u32 = 0x3153bd;
pub(super) const SELECTED: u32 = 0xe4edff;
pub(super) const SURFACE: u32 = 0xffffff;

const WM_KEYDOWN: u32 = 0x0100;
const WM_CHAR: u32 = 0x0102;
const VK_CONTROL: i32 = 0x11;
const VK_MENU: i32 = 0x12;

pub(super) const fn color(rgb: u32) -> u32 {
    ((rgb & 0xff0000) >> 16) | (rgb & 0xff00) | ((rgb & 0xff) << 16)
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateFontW(
        height: i32,
        width: i32,
        escapement: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strikeout: u32,
        charset: u32,
        out_precision: u32,
        clip_precision: u32,
        quality: u32,
        pitch: u32,
        face: *const u16,
    ) -> Handle;
    fn SetDCBrushColor(dc: Handle, rgb: u32) -> u32;
    fn SetBkColor(dc: Handle, rgb: u32) -> u32;
    pub(crate) fn SetBkMode(dc: Handle, mode: i32) -> i32;
    pub(crate) fn SetTextColor(dc: Handle, rgb: u32) -> u32;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn FillRect(dc: Handle, rect: *const Rect, brush: Handle) -> i32;
    pub(crate) fn DrawTextW(
        dc: Handle,
        text: *const u16,
        len: i32,
        rect: *mut Rect,
        flags: u32,
    ) -> i32;
    fn DrawFocusRect(dc: Handle, rect: *const Rect) -> i32;
    fn GetWindowDC(hwnd: Handle) -> Handle;
    fn FrameRect(dc: Handle, rect: *const Rect, brush: Handle) -> i32;
    fn GetFocus() -> Handle;
    fn GetKeyState(key: i32) -> i16;
    fn IsWindowEnabled(hwnd: Handle) -> i32;
    fn InvalidateRect(hwnd: Handle, rect: *const Rect, erase: i32) -> i32;
    fn BeginPaint(hwnd: Handle, paint: *mut Paint) -> Handle;
    fn EndPaint(hwnd: Handle, paint: *const Paint) -> i32;
    fn GetClassNameW(hwnd: Handle, name: *mut u16, size: i32) -> i32;
    fn GetWindowLongPtrW(hwnd: Handle, index: i32) -> isize;
    fn EnumChildWindows(
        hwnd: Handle,
        callback: unsafe extern "system" fn(Handle, isize) -> i32,
        data: isize,
    ) -> i32;
    fn RedrawWindow(hwnd: Handle, rect: *const Rect, region: Handle, flags: u32) -> i32;
    fn SystemParametersInfoW(action: u32, size: u32, data: *mut HighContrast, flags: u32) -> i32;
    fn GetSysColor(index: i32) -> u32;
}

type SubclassProc = unsafe extern "system" fn(Handle, u32, usize, isize, usize, usize) -> isize;
#[link(name = "comctl32")]
unsafe extern "system" {
    fn SetWindowSubclass(hwnd: Handle, proc: SubclassProc, id: usize, data: usize) -> i32;
    fn DefSubclassProc(hwnd: Handle, msg: u32, w: usize, l: isize) -> isize;
    fn RemoveWindowSubclass(hwnd: Handle, proc: SubclassProc, id: usize) -> i32;
}

#[repr(C)]
pub(super) struct Paint {
    dc: Handle,
    erase: i32,
    rect: Rect,
    restore: i32,
    update: i32,
    reserved: [u8; 32],
}

#[repr(C)]
struct HighContrast {
    size: u32,
    flags: u32,
    scheme: *mut u16,
}

pub(super) fn high_contrast() -> bool {
    let mut info = HighContrast {
        size: std::mem::size_of::<HighContrast>() as u32,
        flags: 0,
        scheme: ptr::null_mut(),
    };
    unsafe { SystemParametersInfoW(0x0042, info.size, &mut info, 0) != 0 && info.flags & 1 != 0 }
}

pub(super) fn scale(hwnd: Handle, px: i32) -> i32 {
    px * unsafe { win::GetDpiForWindow(hwnd) }.max(96) as i32 / 96
}

fn font(face: &str, size: i32, dpi: i32, weight: i32) -> Handle {
    unsafe {
        CreateFontW(
            -size * dpi / 96,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            win::wide(face).as_ptr(),
        )
    }
}

pub(crate) fn ui_font(dpi: i32, weight: i32) -> Handle {
    font("Segoe UI", 13, dpi, weight)
}

pub(crate) fn code_font(dpi: i32) -> Handle {
    font("Consolas", 15, dpi, 400)
}

// Shared with Win32 controls that retain HFONTs for their whole lifetime.
pub(crate) fn apply_font(hwnd: Handle, code: bool) {
    static FONTS: OnceLock<Mutex<HashMap<(i32, bool), Handle>>> = OnceLock::new();
    let dpi = scale(hwnd, 96);
    let font = {
        let mut fonts = FONTS.get_or_init(Mutex::default).lock().unwrap();
        *fonts.entry((dpi, code)).or_insert_with(|| {
            if code {
                code_font(dpi)
            } else {
                ui_font(dpi, 400)
            }
        })
    };
    if font != 0 {
        send(hwnd, 0x0030, font as usize, 1);
    }
}

pub(super) fn control_colors(dc: Handle, fg: u32, bg: u32) -> isize {
    unsafe {
        SetTextColor(dc, color(fg));
        SetBkColor(dc, color(bg));
        SetDCBrushColor(dc, color(bg));
        win::GetStockObject(18)
    }
}

pub(super) fn draw_focus(dc: Handle, rect: &Rect) {
    unsafe { DrawFocusRect(dc, rect) };
}

#[repr(C)]
pub(crate) struct DrawItem {
    kind: u32,
    pub(crate) id: u32,
    pub(crate) item: u32,
    action: u32,
    pub(crate) state: u32,
    pub(crate) control: Handle,
    pub(crate) dc: Handle,
    pub(crate) rect: Rect,
    data: usize,
}

pub(crate) fn fill(dc: Handle, rect: &Rect, rgb: u32) {
    unsafe {
        SetDCBrushColor(dc, color(rgb));
        FillRect(dc, rect, win::GetStockObject(18));
    }
}

pub(super) fn selection_colors() -> (u32, u32) {
    if high_contrast() {
        unsafe { (color(GetSysColor(14)), color(GetSysColor(13))) }
    } else {
        (ACCENT, SELECTED)
    }
}

pub(crate) fn draw_text(item: &DrawItem, label: &str, mut rect: Rect, tint: u32, flags: u32) {
    let text = win::wide(label);
    let font = send(item.control, 0x0031, 0, 0);
    unsafe {
        let previous = if font != 0 {
            win::SelectObject(item.dc, font)
        } else {
            0
        };
        SetBkMode(item.dc, 1);
        SetTextColor(item.dc, color(tint));
        DrawTextW(item.dc, text.as_ptr(), -1, &mut rect, 0x8824 | flags);
        if previous != 0 {
            win::SelectObject(item.dc, previous);
        }
    }
}

pub(super) fn class(hwnd: Handle) -> String {
    let mut name = [0; 16];
    let len = unsafe { GetClassNameW(hwnd, name.as_mut_ptr(), name.len() as i32) };
    String::from_utf16_lossy(&name[..len as usize])
}
