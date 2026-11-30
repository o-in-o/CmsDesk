use super::{EM_SETSEL, Handle, Rect, edit_text, send, win};
use std::{
    collections::HashMap,
    ptr,
    sync::{Mutex, OnceLock},
};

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
    pub(super) fn SetBkMode(dc: Handle, mode: i32) -> i32;
    pub(super) fn SetTextColor(dc: Handle, rgb: u32) -> u32;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn FillRect(dc: Handle, rect: *const Rect, brush: Handle) -> i32;
    pub(super) fn DrawTextW(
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
}

type SubclassProc = unsafe extern "system" fn(Handle, u32, usize, isize, usize, usize) -> isize;
#[link(name = "comctl32")]
unsafe extern "system" {
    fn SetWindowSubclass(hwnd: Handle, proc: SubclassProc, id: usize, data: usize) -> i32;
    fn DefSubclassProc(hwnd: Handle, msg: u32, w: usize, l: isize) -> isize;
    fn RemoveWindowSubclass(hwnd: Handle, proc: SubclassProc, id: usize) -> i32;
}

#[repr(C)]
struct Paint {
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

fn high_contrast() -> bool {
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

pub(super) fn ui_font(dpi: i32, weight: i32) -> Handle {
    font("Segoe UI", 13, dpi, weight)
}

pub(super) fn code_font(dpi: i32) -> Handle {
    font("Consolas", 15, dpi, 400)
}

// Shared with Win32 controls that retain HFONTs for their whole lifetime.
pub(super) fn apply_font(hwnd: Handle, code: bool) {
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
pub(super) struct DrawItem {
    kind: u32,
    pub(super) id: u32,
    pub(super) item: u32,
    action: u32,
    pub(super) state: u32,
    pub(super) control: Handle,
    pub(super) dc: Handle,
    pub(super) rect: Rect,
    data: usize,
}

pub(super) fn fill(dc: Handle, rect: &Rect, rgb: u32) {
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

pub(super) fn draw_text(item: &DrawItem, label: &str, mut rect: Rect, tint: u32, flags: u32) {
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

pub(super) fn draw_button(
    item: &DrawItem,
    label: &str,
    primary: bool,
    destructive: bool,
    checked: bool,
) {
    let disabled = item.state & 4 != 0;
    let pressed = item.state & 1 != 0 || checked;
    let (background, foreground, border) = match (disabled, primary, destructive, pressed) {
        (true, _, _, _) => (CHROME, 0x69778c, BORDER),
        (false, true, _, true) => (0x23439f, SURFACE, BORDER),
        (false, true, _, false) => (ACCENT, SURFACE, BORDER),
        (false, false, true, true) => (0xfbe3e5, 0x9b303b, 0xe6bdc2),
        (false, false, true, false) => (0xfff8f8, 0x9b303b, 0xe6bdc2),
        (false, false, false, true) => (SELECTED, INK, BORDER),
        (false, false, false, false) => (SURFACE, INK, BORDER),
    };
    if primary && !disabled {
        fill(item.dc, &item.rect, background);
    } else {
        fill(item.dc, &item.rect, border);
        let inner = Rect {
            left: item.rect.left + 1,
            top: item.rect.top + 1,
            right: item.rect.right - 1,
            bottom: item.rect.bottom - 1,
        };
        fill(item.dc, &inner, background);
    }
    let mut rect = item.rect;
    rect.left += 4;
    rect.right -= 4;
    draw_text(item, label, rect, foreground, 1);
    if item.state & 0x10 != 0 {
        rect.top += 3;
        rect.bottom -= 3;
        unsafe { DrawFocusRect(item.dc, &rect) };
    }
}

pub(super) fn paint_window(hwnd: Handle, msg: u32, w: usize, l: isize) -> Option<isize> {
    if !matches!(msg, 0x0014 | 0x0133 | 0x0134 | 0x0138) || high_contrast() {
        return None;
    }
    match msg {
        0x0014 => {
            fill(w as Handle, &win::rect(hwnd, true).ok()?, CHROME);
            Some(1)
        }
        0x0133 | 0x0134 => Some(control_colors(w as Handle, INK, SURFACE)),
        0x0138 => {
            let (fg, bg) = if class(l) == "Edit" {
                (INK, SIDEBAR_BG)
            } else {
                (INK, CHROME)
            };
            Some(control_colors(w as Handle, fg, bg))
        }
        _ => None,
    }
}

pub(super) fn draw_choice(data: isize) -> isize {
    let item = unsafe { &*(data as *const DrawItem) };
    let selected = item.state & 1 != 0;
    let (fg, bg) = if high_contrast() {
        let dc = item.dc;
        unsafe {
            let bg = GetSysColor(if selected { 13 } else { 5 });
            SetDCBrushColor(dc, bg);
            FillRect(dc, &item.rect, win::GetStockObject(18));
            (color(GetSysColor(if selected { 14 } else { 8 })), None)
        }
    } else {
        (INK, Some(if selected { SELECTED } else { SURFACE }))
    };
    if let Some(bg) = bg {
        fill(item.dc, &item.rect, bg);
    }
    if item.item != u32::MAX {
        let row = item.item as usize;
        let len = send(item.control, 0x018a, row, 0);
        if len >= 0 {
            let mut label = vec![0u16; len as usize + 1];
            send(item.control, 0x0189, row, label.as_mut_ptr() as isize);
            let mut rect = item.rect;
            let margin = scale(item.control, 8);
            rect.left += margin;
            rect.right -= margin;
            draw_text(
                item,
                &String::from_utf16_lossy(&label[..len as usize]),
                rect,
                fg,
                0,
            );
        }
    }
    if item.state & 0x10 != 0 {
        draw_focus(item.dc, &item.rect);
    }
    1
}

#[link(name = "user32")]
unsafe extern "system" {
    fn GetSysColor(index: i32) -> u32;
}

fn class(hwnd: Handle) -> String {
    let mut name = [0; 16];
    let len = unsafe { GetClassNameW(hwnd, name.as_mut_ptr(), name.len() as i32) };
    String::from_utf16_lossy(&name[..len as usize])
}

pub(super) fn field(hwnd: Handle, code: bool, edit: bool) {
    apply_font(hwnd, code);
    if edit {
        let margin = scale(hwnd, 8);
        send(hwnd, 0x00d3, 3, (margin | (margin << 16)) as isize);
    }
    unsafe { SetWindowSubclass(hwnd, field_proc, 0, usize::from(edit)) };
}

unsafe extern "system" fn field_proc(
    hwnd: Handle,
    msg: u32,
    w: usize,
    l: isize,
    id: usize,
    edit: usize,
) -> isize {
    if msg == 0x0082 {
        unsafe { RemoveWindowSubclass(hwnd, field_proc, id) };
    }
    if edit != 0 {
        if msg == WM_KEYDOWN
            && w == usize::from(b'A')
            && unsafe { GetKeyState(VK_CONTROL) < 0 && GetKeyState(VK_MENU) >= 0 }
        {
            send(hwnd, EM_SETSEL, 0, -1);
            return 0;
        }
        if msg == WM_CHAR && w == 1 {
            // TranslateMessage can also queue the control character for Ctrl+A.
            return 0;
        }
    }
    let result = unsafe { DefSubclassProc(hwnd, msg, w, l) };
    if msg == 0x0085 && !high_contrast() {
        if let Ok(rect) = win::rect(hwnd, false) {
            let inner = Rect {
                left: 0,
                top: 0,
                right: rect.width(),
                bottom: rect.height(),
            };
            let dc = unsafe { GetWindowDC(hwnd) };
            if dc != 0 {
                let focused = unsafe { GetFocus() } == hwnd;
                unsafe {
                    SetDCBrushColor(dc, color(if focused { ACCENT } else { BORDER }));
                    FrameRect(dc, &inner, win::GetStockObject(18));
                    win::ReleaseDC(hwnd, dc);
                }
            }
        }
    } else if matches!(msg, 0x0007 | 0x0008 | 0x001a) {
        unsafe { RedrawWindow(hwnd, ptr::null(), 0, 0x0401) };
    }
    result
}

pub(super) fn button(hwnd: Handle, primary: bool) {
    apply_font(hwnd, false);
    unsafe { SetWindowSubclass(hwnd, button_proc, 0, usize::from(primary)) };
}

unsafe extern "system" fn button_proc(
    hwnd: Handle,
    msg: u32,
    w: usize,
    l: isize,
    id: usize,
    primary: usize,
) -> isize {
    if msg == 0x0082 {
        unsafe { RemoveWindowSubclass(hwnd, button_proc, id) };
    }
    if msg == 0x000f
        && !high_contrast()
        && let Ok(rect) = win::rect(hwnd, true)
    {
        let mut paint = unsafe { std::mem::zeroed::<Paint>() };
        let dc = unsafe { BeginPaint(hwnd, &mut paint) };
        if dc == 0 {
            return 0;
        }
        let native_state = send(hwnd, 0x00f2, 0, 0);
        let focused = native_state & 8 != 0;
        let disabled = unsafe { IsWindowEnabled(hwnd) } == 0;
        let style = unsafe { GetWindowLongPtrW(hwnd, -16) } as u32;
        let checked = send(hwnd, 0x00f0, 0, 0) != 0;
        let item = DrawItem {
            kind: 0,
            id: 0,
            item: 0,
            action: 0,
            state: u32::from(native_state & 4 != 0)
                | (u32::from(disabled) << 2)
                | (u32::from(focused) << 4),
            control: hwnd,
            dc,
            rect,
            data: 0,
        };
        let label = edit_text(hwnd, 256).unwrap_or_default();
        if style & 0xf == 3 && style & 0x1000 == 0 {
            draw_checkbox(&item, &label, checked);
        } else {
            draw_button(&item, &label, primary != 0, false, checked);
        }
        unsafe { EndPaint(hwnd, &paint) };
        return 0;
    }
    let result = unsafe { DefSubclassProc(hwnd, msg, w, l) };
    if matches!(
        msg,
        0x0007 | 0x0008 | 0x000a | 0x000c | 0x001a | 0x00f1 | 0x00f3 | 0x00f4
    ) {
        unsafe { InvalidateRect(hwnd, ptr::null(), 0) };
    }
    result
}

fn draw_checkbox(item: &DrawItem, label: &str, checked: bool) {
    fill(item.dc, &item.rect, CHROME);
    let size = scale(item.control, 15);
    let top = item.rect.top + (item.rect.height() - size) / 2;
    let mut box_rect = Rect {
        left: item.rect.left + 1,
        top,
        right: item.rect.left + 1 + size,
        bottom: top + size,
    };
    fill(item.dc, &box_rect, if checked { ACCENT } else { BORDER });
    if checked {
        draw_text(item, "✓", box_rect, SURFACE, 1);
    } else {
        box_rect.left += 1;
        box_rect.top += 1;
        box_rect.right -= 1;
        box_rect.bottom -= 1;
        fill(item.dc, &box_rect, SURFACE);
    }
    let mut label_rect = item.rect;
    label_rect.left += size + scale(item.control, 6);
    draw_text(
        item,
        label,
        label_rect,
        if item.state & 4 != 0 { MUTED } else { INK },
        0,
    );
    if item.state & 0x10 != 0 {
        draw_focus(item.dc, &label_rect);
    }
}

pub(super) fn style_native_dialog(hwnd: Handle, primary: i32) {
    unsafe {
        SetWindowSubclass(hwnd, native_dialog_proc, 0, primary as usize);
        EnumChildWindows(hwnd, style_native_child, primary as isize);
    }
}

unsafe extern "system" fn style_native_child(hwnd: Handle, primary: isize) -> i32 {
    match class(hwnd).as_str() {
        "Button" if matches!(unsafe { GetWindowLongPtrW(hwnd, -16) } & 0xf, 0 | 1 | 3) => {
            button(hwnd, unsafe { win::GetDlgCtrlID(hwnd) } as isize == primary);
        }
        "Edit" => field(hwnd, false, true),
        "Static" => apply_font(hwnd, false),
        _ => {}
    }
    1
}

unsafe extern "system" fn native_dialog_proc(
    hwnd: Handle,
    msg: u32,
    w: usize,
    l: isize,
    id: usize,
    primary: usize,
) -> isize {
    if msg == 0x0082 {
        unsafe { RemoveWindowSubclass(hwnd, native_dialog_proc, id) };
    }
    if let Some(result) = paint_window(hwnd, msg, w, l) {
        return result;
    }
    let result = unsafe { DefSubclassProc(hwnd, msg, w, l) };
    if msg == 0x02e0 {
        unsafe { EnumChildWindows(hwnd, style_native_child, primary as isize) };
    }
    result
}

pub(super) fn text_height(hwnd: Handle, label: &str, width: i32) -> i32 {
    let dc = unsafe { win::GetDC(hwnd) };
    if dc == 0 {
        return 0;
    }
    let mut rect = Rect {
        right: width,
        ..Rect::default()
    };
    let font = send(hwnd, 0x0031, 0, 0);
    unsafe {
        let previous = win::SelectObject(dc, font);
        DrawTextW(dc, win::wide(label).as_ptr(), -1, &mut rect, 0x0c10);
        if previous != 0 {
            win::SelectObject(dc, previous);
        }
        win::ReleaseDC(hwnd, dc);
    }
    rect.height()
}

#[repr(C)]
#[derive(Default)]
pub(super) struct TabItem {
    pub(super) mask: u32,
    pub(super) state: u32,
    pub(super) state_mask: u32,
    pub(super) text: *mut u16,
    pub(super) capacity: i32,
    pub(super) image: i32,
    pub(super) data: isize,
}

pub(super) fn style_tabs(hwnd: Handle) {
    unsafe { SetWindowSubclass(hwnd, tab_proc, 0, 0) };
}

unsafe extern "system" fn tab_proc(
    hwnd: Handle,
    msg: u32,
    w: usize,
    l: isize,
    id: usize,
    _: usize,
) -> isize {
    if msg == 0x0082 {
        unsafe { RemoveWindowSubclass(hwnd, tab_proc, id) };
    }
    if msg == 0x000f
        && !high_contrast()
        && let Ok(area) = win::rect(hwnd, true)
    {
        let mut paint = unsafe { std::mem::zeroed::<Paint>() };
        let dc = unsafe { BeginPaint(hwnd, &mut paint) };
        if dc != 0 {
            draw_tabs(hwnd, dc, area);
            unsafe { EndPaint(hwnd, &paint) };
        }
        return 0;
    }
    let result = unsafe { DefSubclassProc(hwnd, msg, w, l) };
    if matches!(
        msg,
        0x0005 | 0x0007 | 0x0008 | 0x001a | 0x0100 | 0x0201 | 0x130c | 0x133d
    ) {
        unsafe { InvalidateRect(hwnd, ptr::null(), 0) };
    }
    result
}

fn draw_tabs(hwnd: Handle, dc: Handle, area: Rect) {
    fill(dc, &area, FRAME);
    fill(
        dc,
        &Rect {
            top: area.bottom - 1,
            ..area
        },
        BORDER,
    );
    let selected = send(hwnd, 0x130b, 0, 0);
    let focused = unsafe { GetFocus() } == hwnd;
    let focus_index = send(hwnd, 0x132f, 0, 0);
    let count = send(hwnd, 0x1304, 0, 0);
    for index in 0..count {
        let mut rect = Rect::default();
        let mut label = [0u16; 128];
        let tab = TabItem {
            mask: 1,
            text: label.as_mut_ptr(),
            capacity: label.len() as i32,
            ..TabItem::default()
        };
        if send(hwnd, 0x130a, index as usize, &mut rect as *mut _ as isize) == 0
            || send(hwnd, 0x133c, index as usize, &tab as *const _ as isize) == 0
        {
            continue;
        }
        let length = label.iter().position(|&c| c == 0).unwrap_or(label.len());
        let item = DrawItem {
            kind: 0,
            id: 0,
            item: 0,
            action: 0,
            state: 0,
            control: hwnd,
            dc,
            rect,
            data: 0,
        };
        if index == selected {
            fill(dc, &rect, SURFACE);
            fill(
                dc,
                &Rect {
                    top: rect.bottom - scale(hwnd, 2),
                    ..rect
                },
                ACCENT,
            );
        } else {
            fill(dc, &rect, CHROME);
        }
        draw_text(
            &item,
            &String::from_utf16_lossy(&label[..length]),
            rect,
            if index == selected { ACCENT } else { INK },
            1,
        );
        if focused && index == focus_index {
            let inset = scale(hwnd, 3);
            draw_focus(
                dc,
                &Rect {
                    left: rect.left + inset,
                    top: rect.top + inset,
                    right: rect.right - inset,
                    bottom: rect.bottom - inset,
                },
            );
        }
    }
}
