use super::*;

pub(crate) fn paint_window(hwnd: Handle, msg: u32, w: usize, l: isize) -> Option<isize> {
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

pub(crate) fn draw_choice(data: isize) -> isize {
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

pub(crate) fn style_native_dialog(hwnd: Handle, primary: i32) {
    unsafe {
        SetWindowSubclass(hwnd, native_dialog_proc, 0, primary as usize);
        EnumChildWindows(hwnd, style_native_child, primary as isize);
    }
}

pub(super) unsafe extern "system" fn style_native_child(hwnd: Handle, primary: isize) -> i32 {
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

pub(crate) fn text_height(hwnd: Handle, label: &str, width: i32) -> i32 {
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
