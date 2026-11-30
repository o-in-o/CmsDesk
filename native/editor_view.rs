use super::theme::{
    self, ACCENT, CHROME, DrawItem, FRAME, INK, MUTED, SELECTED, SIDEBAR_BG, draw_text, fill,
};
use super::{
    CHECK, EM_SETSEL, FLOW, Handle, MAX_SOURCE, PAUSE, RECORD, RUN, RUN_OPTIONS, Rect, Result,
    SOURCE, STOP, WINDOWS, WS_TABSTOP, WS_VSCROLL, child, edit_text, position, send, set_text, win,
};
use crate::localization::text;
use std::{cell::Cell, ffi::c_void, ptr};

pub(super) const OUTLINE: u16 = 131;
pub(super) const JOURNAL: u16 = 132;
pub(super) const STATUS: u16 = 133;
pub(super) const REFRESH: usize = 2;
const SIDEBAR: u16 = 134;
const FILE_TAB: u16 = 135;
const LOG_TITLE: u16 = 136;
const GUTTER: u16 = 137;
const ENCODING: u16 = 138;
const MAX_HIGHLIGHT: usize = 64 * 1024;
const MAX_OUTLINE: usize = 300;
const BS_OWNERDRAW: u32 = 0x0b;
const GWLP_USERDATA: i32 = -21;

pub(super) fn button(hwnd: Handle, label: &str, id: u16) -> Result<Handle> {
    child(hwnd, "BUTTON", label, WS_TABSTOP | BS_OWNERDRAW, id)
}

#[link(name = "user32")]
unsafe extern "system" {
    fn GetDlgCtrlID(hwnd: Handle) -> i32;
    fn GetDlgItem(hwnd: Handle, id: i32) -> Handle;
    fn InvalidateRect(hwnd: Handle, rect: *const Rect, erase: i32) -> i32;
    fn GetWindowLongPtrW(hwnd: Handle, index: i32) -> isize;
    fn SetWindowLongPtrW(hwnd: Handle, index: i32, value: isize) -> isize;
}

type SubclassProc = unsafe extern "system" fn(Handle, u32, usize, isize, usize, usize) -> isize;
#[link(name = "comctl32")]
unsafe extern "system" {
    fn SetWindowSubclass(hwnd: Handle, proc: SubclassProc, id: usize, data: usize) -> i32;
    fn RemoveWindowSubclass(hwnd: Handle, proc: SubclassProc, id: usize) -> i32;
    fn DefSubclassProc(hwnd: Handle, msg: u32, w: usize, l: isize) -> isize;
}

unsafe extern "system" fn source_proc(
    hwnd: Handle,
    msg: u32,
    w: usize,
    l: isize,
    id: usize,
    gutter: usize,
) -> isize {
    unsafe {
        if msg == 0x82 {
            RemoveWindowSubclass(hwnd, source_proc, id);
        }
        let result = DefSubclassProc(hwnd, msg, w, l);
        if msg == 0x0f {
            InvalidateRect(gutter as Handle, ptr::null(), 0);
        }
        result
    }
}

pub(super) struct View {
    hwnd: Handle,
    source: Handle,
    log: Handle,
    target: Handle,
    heading: Handle,
    outline: Handle,
    tab: Handle,
    gutter: Handle,
    log_title: Handle,
    encoding: Handle,
    outline_rows: Vec<usize>,
    highlighted: bool,
    fonts: Cell<(i32, [Handle; 3])>,
}

impl Drop for View {
    fn drop(&mut self) {
        delete_fonts(self.fonts.get().1);
    }
}

fn delete_fonts(fonts: [Handle; 3]) {
    for font in fonts.into_iter().filter(|&font| font != 0) {
        unsafe { win::DeleteObject(font) };
    }
}

impl View {
    pub(super) fn new(hwnd: Handle, source: Handle, log: Handle, target: Handle) -> Result<Self> {
        let label = |text, id| child(hwnd, "STATIC", text, 0x200 | 0x4000, id);
        let gutter = child(hwnd, "STATIC", "", 0x0d, GUTTER)?;
        let view = Self {
            hwnd,
            source,
            log,
            target,
            heading: label(&format!("   {}", text::OUTLINE.get()), SIDEBAR)?,
            outline: child(
                hwnd,
                "LISTBOX",
                "",
                WS_TABSTOP | WS_VSCROLL | 1 | 0x10 | 0x40 | 0x100,
                OUTLINE,
            )?,
            tab: label("", FILE_TAB)?,
            gutter,
            log_title: label(&format!("   {}", text::RUN_LOG.get()), LOG_TITLE)?,
            encoding: child(hwnd, "STATIC", "UTF-8   ·   CMS", 0x201, ENCODING)?,
            outline_rows: Vec::new(),
            highlighted: false,
            fonts: Cell::new((0, [0; 3])),
        };
        send(view.outline, 0x019f, 0, 0);
        unsafe { SetWindowSubclass(source, source_proc, 1, gutter as usize) };
        Ok(view)
    }

    pub(super) fn update_fonts(
        &self,
        dpi: i32,
        status: Handle,
        toolbar: &[(Handle, i32)],
        flow_buttons: [Handle; 7],
    ) {
        if self.fonts.get().0 == dpi {
            return;
        }
        let ui = theme::ui_font(dpi, 400);
        let code = theme::code_font(dpi);
        let heading = theme::ui_font(dpi, 600);
        if [ui, code, heading].contains(&0) {
            delete_fonts([ui, code, heading]);
            return;
        }
        for control in [self.outline, self.encoding, self.log, status]
            .into_iter()
            .chain(toolbar.iter().map(|(h, _)| *h))
            .chain(flow_buttons)
        {
            send(control, 0x0030, ui as usize, 1);
        }
        for control in [self.heading, self.tab, self.log_title, toolbar[0].0] {
            send(control, 0x0030, heading as usize, 1);
        }
        for control in [self.source, self.gutter] {
            send(control, 0x0030, code as usize, 1);
        }
        let margin = 12 * dpi / 96;
        for control in [self.source, self.log] {
            send(control, 0x00d3, 3, (margin | (margin << 16)) as isize);
        }
        send(self.outline, 0x01a0, 0, (25 * dpi / 96) as isize);
        delete_fonts(self.fonts.replace((dpi, [ui, code, heading])).1);
    }

    pub(super) fn set_file(&self, file: &str, dirty: bool) {
        let marker = if dirty { "  •" } else { "" };
        set_text(self.tab, &format!("   {file}{marker}"));
    }

    pub(super) fn set_target(&self, title: &str) {
        let mut label = title.chars().take(22).collect::<String>();
        if title.chars().count() > 22 {
            label.push('…');
        }
        set_text(self.target, &label);
    }

    pub(super) fn localize(&mut self, desktop_target: bool) {
        set_text(self.heading, &format!("   {}", text::OUTLINE.get()));
        set_text(self.log_title, &format!("   {}", text::RUN_LOG.get()));
        if desktop_target {
            self.set_target(text::DESKTOP.get());
        }
        if let Ok(source) = edit_text(self.source, MAX_SOURCE) {
            self.refresh_outline(&source);
        }
    }

    pub(super) fn layout(
        &self,
        width: i32,
        top: i32,
        bottom: i32,
        log: i32,
        d: impl Fn(i32) -> i32,
        flow: bool,
    ) {
        let side = d(260).min(width / 3);
        let start = side + 1;
        let numbers = d(51);
        let content = width - start;
        let header_height = d(35);
        let editor_top = top + header_height + 1;
        let log_top = bottom - log;
        position(self.heading, 0, top, side, header_height);
        position(self.outline, 0, editor_top, side, bottom - editor_top);
        position(self.tab, start, top, content, header_height);
        let editor_height = log_top - editor_top - i32::from(log > 0);
        position(self.gutter, start, editor_top, numbers, editor_height);
        position(
            self.source,
            start + numbers,
            editor_top,
            content - numbers,
            editor_height,
        );
        let log_left = if flow { 0 } else { start };
        let log_header = d(29).min(log);
        position(
            self.log_title,
            log_left,
            log_top,
            width - log_left,
            log_header,
        );
        position(
            self.log,
            log_left,
            log_top + log_header,
            width - log_left,
            log - log_header,
        );
        position(
            self.encoding,
            width - d(128) + 1,
            bottom + 1,
            d(128) - 1,
            d(29) - 1,
        );
        unsafe {
            for control in [
                self.heading,
                self.outline,
                self.tab,
                self.gutter,
                self.source,
                self.encoding,
            ] {
                win::ShowWindow(control, if flow { 0 } else { 5 });
            }
            win::ShowWindow(self.log_title, if log > 0 { 5 } else { 0 });
            win::ShowWindow(self.log, if log > 0 { 5 } else { 0 });
        }
    }

    pub(super) fn schedule_refresh(&self) {
        unsafe { win::SetTimer(self.hwnd, REFRESH, 220, ptr::null()) };
    }

    pub(super) fn refresh(&mut self) {
        unsafe { win::KillTimer(self.hwnd, REFRESH) };
        let Ok(text) = edit_text(self.source, MAX_SOURCE) else {
            return;
        };
        self.refresh_outline(&text);
        let syntax = text.len() <= MAX_HIGHLIGHT;
        let mut spans = Vec::new();
        let mut offset = 0;
        if syntax {
            for line in text.split('\n') {
                if spans.len() >= 1800 {
                    break;
                }
                let line = line.trim_end_matches('\r');
                syntax_spans(line, offset, &mut spans);
                offset += line.encode_utf16().count() as i32 + 1;
            }
        }
        if syntax || self.highlighted {
            self.highlighted = format_source(self.source, &spans) && syntax;
        }
        unsafe { InvalidateRect(self.gutter, ptr::null(), 1) };
    }

    fn refresh_outline(&mut self, source: &str) {
        let selection = send(self.outline, 0x0188, 0, 0);
        let previous = self.outline_rows.get(selection as usize).copied();
        let top = send(self.outline, 0x018e, 0, 0);
        send(self.outline, 0x000b, 0, 0);
        send(self.outline, 0x0184, 0, 0);
        self.outline_rows.clear();
        for (row, line) in source.split('\n').enumerate() {
            if self.outline_rows.len() >= MAX_OUTLINE {
                break;
            }
            let line = line.trim_end_matches('\r');
            let statement = line.trim_start();
            if !statement.is_empty() && !statement.starts_with("//") && !statement.starts_with('#')
            {
                let label = statement_label(statement);
                let item = win::wide(&format!("{}\t{label}", row + 1));
                if send(self.outline, 0x0180, 0, item.as_ptr() as isize) >= 0 {
                    self.outline_rows.push(row);
                }
            }
        }
        if let Some(i) = previous.and_then(|row| self.outline_rows.iter().position(|r| *r == row)) {
            send(self.outline, 0x0186, i, 0);
        }
        if top >= 0 {
            send(self.outline, 0x0197, top as usize, 0);
        }
        send(self.outline, 0x000b, 1, 0);
        unsafe { InvalidateRect(self.outline, ptr::null(), 1) };
    }

    pub(super) fn jump_to_selection(&self) {
        let i = send(self.outline, 0x0188, 0, 0);
        let Some(row) = self.outline_rows.get(i as usize) else {
            return;
        };
        self.jump_to_line(row + 1);
    }

    pub(super) fn jump_to_line(&self, line: usize) -> bool {
        let start = send(self.source, 0x00bb, line - 1, 0);
        if start < 0 {
            return false;
        }
        let len = send(self.source, 0x00c1, start as usize, 0);
        send(self.source, EM_SETSEL, start as usize, start + len.max(0));
        send(self.source, 0x00b7, 0, 0);
        true
    }

    pub(super) fn mark_paused_line(&self, line: Option<usize>) {
        unsafe { SetWindowLongPtrW(self.gutter, GWLP_USERDATA, line.unwrap_or(0) as isize) };
        if let Some(line) = line {
            let first = send(self.source, 0x00ce, 0, 0);
            send(
                self.source,
                0x00b6,
                0,
                line.saturating_sub(3) as isize - first,
            );
        }
        unsafe { InvalidateRect(self.gutter, ptr::null(), 0) };
    }
}

fn statement_label(statement: &str) -> String {
    let name = statement
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .next()
        .unwrap_or("");
    let translated = match name.to_ascii_uppercase().as_str() {
        "LCLICK" => text::MOUSE_CLICK.get(),
        "RCLICK" => text::RIGHT_CLICK.get(),
        "DBLCLICK" => text::DOUBLE_CLICK.get(),
        "WAIT" | "WAITMS" => text::WAIT.get(),
        "KEYSTRING" => text::TYPE_TEXT.get(),
        "KEYPRESS" => text::KEY_PRESS.get(),
        "PRINT" | "LOGWRITE" => text::LOG_MESSAGE.get(),
        _ => return statement.chars().take(160).collect(),
    };
    translated.into()
}

fn syntax_spans(line: &str, mut offset: i32, spans: &mut Vec<(i32, i32, u32)>) {
    let mut rest = line;
    while let Some(first) = rest.chars().next() {
        let (bytes, tint) = if rest.starts_with("//") {
            (rest.len(), Some(0x687894))
        } else if first == '"' {
            (
                rest[1..].find('"').map_or(rest.len(), |i| i + 2),
                Some(0x28705a),
            )
        } else if first.is_ascii_alphanumeric() || "_$#.".contains(first) {
            let size = 1 + rest.as_bytes()[1..]
                .iter()
                .take_while(|c| c.is_ascii_alphanumeric() || b"_.".contains(c))
                .count();
            let token = &rest[..size];
            let tint = match first {
                '#' => Some(0x744998),
                '$' => None,
                c if c.is_ascii_digit() => Some(0x97520f),
                _ => {
                    let name = token.to_ascii_uppercase();
                    (crate::commands::lookup(&name).is_some()
                        || matches!(
                            name.as_str(),
                            "IF" | "ELSE"
                                | "END_IF"
                                | "WHILE"
                                | "END_CYC"
                                | "FOR"
                                | "SUB"
                                | "END_SUB"
                                | "SWITCH"
                                | "CASE"
                                | "AND"
                                | "OR"
                                | "NOT"
                                | "GOTO"
                                | "RETURN"
                        ))
                    .then_some(0x334dab)
                }
            };
            (size, tint)
        } else {
            (first.len_utf8(), None)
        };
        let end = offset + rest[..bytes].encode_utf16().count() as i32;
        if let Some(tint) = tint {
            spans.push((offset, end, theme::color(tint)));
        }
        if spans.len() >= 1800 {
            break;
        }
        rest = &rest[bytes..];
        offset = end;
    }
}

// TOM ranges let Rich Edit apply display formatting without changing the caret
// or adding formatting operations to the script's undo history.
type Interface = *mut *const *const c_void;
struct Com(Interface);
impl Com {
    fn method(&self, slot: usize) -> *const c_void {
        unsafe { *(*self.0).add(slot) }
    }
}
impl Drop for Com {
    fn drop(&mut self) {
        let release: unsafe extern "system" fn(Interface) -> u32 =
            unsafe { std::mem::transmute(self.method(2)) };
        unsafe { release(self.0) };
    }
}

fn format_source(source: Handle, spans: &[(i32, i32, u32)]) -> bool {
    // IID_ITextDocument, in the native GUID layout.
    const DOCUMENT: [u32; 4] = [0x8cc497c0, 0x11ce_a1df, 0xaa009880, 0x5dbe4700];
    let mut ole: Interface = ptr::null_mut();
    if send(source, 0x043c, 0, ptr::addr_of_mut!(ole) as isize) == 0 || ole.is_null() {
        return false;
    }
    let ole = Com(ole);
    let query: unsafe extern "system" fn(Interface, *const u32, *mut Interface) -> i32 =
        unsafe { std::mem::transmute(ole.method(0)) };
    let mut doc = ptr::null_mut();
    if unsafe { query(ole.0, DOCUMENT.as_ptr(), &mut doc) } < 0 || doc.is_null() {
        return false;
    }
    let doc = Com(doc);
    let undo: unsafe extern "system" fn(Interface, i32, *mut i32) -> i32 =
        unsafe { std::mem::transmute(doc.method(22)) };
    let mut count = 0;
    if unsafe { undo(doc.0, -9999995, &mut count) } < 0 {
        return false;
    }
    let range_fn: unsafe extern "system" fn(Interface, i32, i32, *mut Interface) -> i32 =
        unsafe { std::mem::transmute(doc.method(24)) };
    send(source, 0x000b, 0, 0);
    let length = unsafe { win::GetWindowTextLengthW(source) };
    for (start, end, tint) in
        std::iter::once((0, length + 1, theme::color(0x364358))).chain(spans.iter().copied())
    {
        let mut range = ptr::null_mut();
        if unsafe { range_fn(doc.0, start, end, &mut range) } < 0 || range.is_null() {
            continue;
        }
        let range = Com(range);
        let get_font: unsafe extern "system" fn(Interface, *mut Interface) -> i32 =
            unsafe { std::mem::transmute(range.method(18)) };
        let mut font = ptr::null_mut();
        if unsafe { get_font(range.0, &mut font) } < 0 || font.is_null() {
            continue;
        }
        let font = Com(font);
        let set_color: unsafe extern "system" fn(Interface, i32) -> i32 =
            unsafe { std::mem::transmute(font.method(25)) };
        unsafe { set_color(font.0, tint as i32) };
    }
    unsafe { undo(doc.0, -9999994, &mut count) };
    send(source, 0x000b, 1, 0);
    unsafe { InvalidateRect(source, ptr::null(), 0) };
    true
}

pub(super) fn paint(hwnd: Handle, msg: u32, w: usize, l: isize) -> Option<isize> {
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

pub(super) fn draw_flow_button(data: isize, destructive: bool) -> isize {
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
