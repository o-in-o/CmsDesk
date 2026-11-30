use super::*;

#[repr(C)]
#[derive(Default)]
pub(crate) struct TabItem {
    pub(crate) mask: u32,
    pub(crate) state: u32,
    pub(crate) state_mask: u32,
    pub(crate) text: *mut u16,
    pub(crate) capacity: i32,
    pub(crate) image: i32,
    pub(crate) data: isize,
}

pub(crate) fn style_tabs(hwnd: Handle) {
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
