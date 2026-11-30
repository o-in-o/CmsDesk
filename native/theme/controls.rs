use super::*;
use crate::ui::edit_text;

pub(crate) fn draw_button(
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

pub(crate) fn field(hwnd: Handle, code: bool, edit: bool) {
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

pub(crate) fn button(hwnd: Handle, primary: bool) {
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

pub(super) fn draw_checkbox(item: &DrawItem, label: &str, checked: bool) {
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
