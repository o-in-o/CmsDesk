use super::*;
use std::ffi::c_void;

pub(super) fn statement_label(statement: &str) -> String {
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

pub(super) fn syntax_spans(line: &str, mut offset: i32, spans: &mut Vec<(i32, i32, u32)>) {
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

pub(super) fn format_source(source: Handle, spans: &[(i32, i32, u32)]) -> bool {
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
