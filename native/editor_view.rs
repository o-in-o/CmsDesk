use super::theme;
use super::{
    EM_SETSEL, Handle, MAX_SOURCE, Rect, Result, WS_TABSTOP, WS_VSCROLL, child, edit_text,
    position, send, set_text, win,
};
use crate::localization::text;
use std::{cell::Cell, ptr};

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

#[path = "editor_view/paint.rs"]
mod paint;
#[path = "editor_view/syntax.rs"]
mod syntax;
pub(super) use paint::{draw_flow_button, paint};
use syntax::{format_source, statement_label, syntax_spans};
