use super::super::{CHECK, FLOW, PAUSE, RECORD, RUN, RUN_OPTIONS, SOURCE, STOP, WINDOWS};
use super::*;
use crate::theme::{ACCENT, CHROME, DrawItem, FRAME, INK, MUTED, SELECTED, SIDEBAR_BG};
use crate::theme::{draw_text, fill};

pub(crate) fn paint(hwnd: Handle, msg: u32, w: usize, l: isize) -> Option<isize> {
    if msg == 0x14 {
        let rect = win::rect(hwnd, true).ok()?;
        fill(w as Handle, &rect, FRAME);
        return Some(1);
    }
    if msg == 0x2b
        && matches!(
            w as u16,
            RUN | RUN_OPTIONS | PAUSE | STOP | RECORD | CHECK | WINDOWS | FLOW | GUTTER | OUTLINE
        )
    {
        let item = unsafe { &*(l as *const DrawItem) };
        match w as u16 {
            GUTTER => draw_gutter(hwnd, item),
            OUTLINE => draw_outline(item),
            _ => draw_toolbar_button(item, false),
        }
        return Some(1);
    }
    if !matches!(msg, 0x0133 | 0x0134 | 0x0138) {
        return None;
    }
    let id = unsafe { GetDlgCtrlID(l) } as u16;
    let (fg, bg) = match id {
        SIDEBAR | OUTLINE => (INK, SIDEBAR_BG),
        FILE_TAB => (INK, 0xffffff),
        LOG_TITLE => (INK, CHROME),
        JOURNAL => (INK, SIDEBAR_BG),
        STATUS | ENCODING => (MUTED, CHROME),
        _ => return None,
    };
    Some(theme::control_colors(w as Handle, fg, bg))
}

fn draw_outline(item: &DrawItem) {
    let selected = item.state & 1 != 0;
    fill(
        item.dc,
        &item.rect,
        if selected { SELECTED } else { SIDEBAR_BG },
    );
    if item.item == u32::MAX {
        return;
    }
    let row = item.item as usize;
    let len = send(item.control, 0x018a, row, 0);
    if len < 0 {
        return;
    }
    let mut text = vec![0u16; len as usize + 1];
    send(item.control, 0x0189, row, text.as_mut_ptr() as isize);
    let text = String::from_utf16_lossy(&text[..len as usize]);
    let Some((line, label)) = text.split_once('\t') else {
        return;
    };
    let d = |px: i32| px * unsafe { win::GetDpiForWindow(item.control) }.max(96) as i32 / 96;
    let mut rect = item.rect;
    rect.left += d(8);
    rect.right = rect.left + d(32);
    draw_text(item, line, rect, if selected { ACCENT } else { MUTED }, 2);
    rect.left = rect.right + d(12);
    rect.right = item.rect.right - d(12);
    draw_text(item, label, rect, INK, 0);
    if item.state & 0x10 != 0 {
        theme::draw_focus(item.dc, &item.rect);
    }
}

pub(crate) fn draw_flow_button(data: isize, destructive: bool) -> isize {
    let item = unsafe { &*(data as *const DrawItem) };
    draw_toolbar_button(item, destructive);
    1
}

fn draw_toolbar_button(item: &DrawItem, destructive: bool) {
    let label = edit_text(item.control, 80).unwrap_or_default();
    let label = if item.id == u32::from(RUN_OPTIONS) {
        if label == text::CUSTOM_RUN_OPTIONS.get() {
            "▾ •"
        } else {
            "▾"
        }
    } else {
        &label
    };
    theme::draw_button(item, label, item.id == u32::from(RUN), destructive, false);
}

fn draw_gutter(hwnd: Handle, item: &DrawItem) {
    fill(item.dc, &item.rect, SIDEBAR_BG);
    let source = unsafe { GetDlgItem(hwnd, i32::from(SOURCE)) };
    if source == 0 {
        return;
    }
    let first = send(source, 0x00ce, 0, 0).max(0) as usize;
    let total = send(source, 0x00ba, 0, 0).max(1) as usize;
    let paused = unsafe { GetWindowLongPtrW(item.control, GWLP_USERDATA) } as usize;
    unsafe {
        theme::SetBkMode(item.dc, 1);
        theme::SetTextColor(item.dc, theme::color(MUTED));
    }
    for line in first..total.min(first + item.rect.height().max(0) as usize) {
        let start = send(source, 0x00bb, line, 0);
        if start < 0 {
            break;
        }
        let mut point = win::Point::default();
        send(source, 0x00d6, ptr::addr_of_mut!(point) as usize, start);
        if point.y >= item.rect.bottom {
            break;
        }
        let number = win::wide(&(line + 1).to_string());
        let mut rect = Rect {
            top: point.y,
            right: item.rect.right - 8,
            ..item.rect
        };
        if paused == line + 1 {
            let (fg, bg) = theme::selection_colors();
            unsafe { theme::DrawTextW(item.dc, number.as_ptr(), -1, &mut rect, 0xc20) };
            rect.right = item.rect.right;
            fill(item.dc, &rect, bg);
            rect.right -= 8;
            unsafe {
                theme::SetTextColor(item.dc, theme::color(fg));
                theme::DrawTextW(item.dc, number.as_ptr(), -1, &mut rect, 0x822);
                theme::SetTextColor(item.dc, theme::color(MUTED));
            }
        } else {
            unsafe { theme::DrawTextW(item.dc, number.as_ptr(), -1, &mut rect, 0x822) };
        }
    }
}
