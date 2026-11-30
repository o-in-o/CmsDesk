use super::{
    EM_REPLACESEL, EM_SETSEL, Handle, MAX_SOURCE, Result, edit_text, ptr, send, theme, win,
};
use crate::localization::text;
use std::cell::UnsafeCell;

const FR_DOWN: u32 = 1;
const FR_MATCHCASE: u32 = 4;
const FR_REPLACE: u32 = 0x10;
const FR_REPLACEALL: u32 = 0x20;
const FR_DIALOGTERM: u32 = 0x40;
const FR_ENABLEHOOK: u32 = 0x100;
const FR_HIDEWHOLEWORD: u32 = 0x10000;
const FR_HIDEMATCHCASE: u32 = 0x8000;
const FR_MATCH_DIACRITICS: u32 = 0x20000000;
const FR_MATCH_KASHIDA: u32 = 0x40000000;
const FR_MATCH_ALEF_HAMZA: u32 = 0x80000000;
const FIELD_CAPACITY: usize = 1024;

#[repr(C)]
#[derive(Default)]
struct FindReplace {
    size: u32,
    owner: Handle,
    instance: Handle,
    flags: u32,
    find: *mut u16,
    replacement: *mut u16,
    find_length: u16,
    replacement_length: u16,
    custom: isize,
    hook: Option<win::WndProc>,
    template: *const u16,
}

#[link(name = "comdlg32")]
unsafe extern "system" {
    fn ReplaceTextW(request: *mut FindReplace) -> Handle;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterWindowMessageW(name: *const u16) -> u32;
}

struct Data {
    request: FindReplace,
    find: [u16; FIELD_CAPACITY],
    replacement: [u16; FIELD_CAPACITY],
}

pub(super) struct Search {
    data: Box<UnsafeCell<Data>>,
    pub(super) handle: Handle,
    pub(super) message: u32,
}

impl Search {
    pub(super) fn new(owner: Handle) -> Result<Self> {
        let message = unsafe { RegisterWindowMessageW(win::wide("commdlg_FindReplace").as_ptr()) };
        win::require(message != 0, "RegisterWindowMessageW")?;
        Ok(Self {
            data: Box::new(UnsafeCell::new(Data {
                request: FindReplace {
                    size: std::mem::size_of::<FindReplace>() as u32,
                    owner,
                    ..FindReplace::default()
                },
                find: [0; FIELD_CAPACITY],
                replacement: [0; FIELD_CAPACITY],
            })),
            handle: 0,
            message,
        })
    }

    pub(super) fn open(&mut self) -> Result<()> {
        if self.handle != 0 {
            unsafe { win::SetForegroundWindow(self.handle) };
            return Ok(());
        }
        let data = self.data.get();
        // Windows retains these pointers for the lifetime of the modeless dialog.
        self.handle = unsafe {
            (*data).request.flags =
                FR_DOWN | FR_MATCHCASE | FR_HIDEMATCHCASE | FR_HIDEWHOLEWORD | FR_ENABLEHOOK;
            (*data).request.hook = Some(style_dialog);
            (*data).request.find = ptr::addr_of_mut!((*data).find).cast();
            (*data).request.replacement = ptr::addr_of_mut!((*data).replacement).cast();
            (*data).request.find_length = FIELD_CAPACITY as u16;
            (*data).request.replacement_length = FIELD_CAPACITY as u16;
            ReplaceTextW(ptr::addr_of_mut!((*data).request))
        };
        win::require(self.handle != 0, "ReplaceTextW")
    }

    pub(super) fn repeat(&self, source: Handle) -> &'static str {
        let find = unsafe { field(&(*self.data.get()).find) };
        find_next(source, &find)
    }

    pub(super) fn action(
        &mut self,
        notification: isize,
        source: Handle,
        writable: bool,
    ) -> Result<(&'static str, bool)> {
        let data = self.data.get();
        if self.handle == 0 || unsafe { ptr::addr_of!((*data).request) } as isize != notification {
            return Ok(("", false));
        }
        let flags = unsafe { (*data).request.flags };
        if flags & FR_DIALOGTERM != 0 {
            self.handle = 0;
            return Ok(("", false));
        }
        let find = unsafe { field(&(*data).find) };
        if find.is_empty() {
            return Ok(("", false));
        }
        if flags & (FR_REPLACE | FR_REPLACEALL) == 0 {
            return Ok((find_next(source, &find), false));
        }
        if !writable {
            return Err(text::REPLACE_LOCKED.get().into());
        }
        let replacement = unsafe { field(&(*data).replacement) };
        if flags & FR_REPLACEALL != 0 {
            let original = edit_text(source, MAX_SOURCE)?;
            let matches = original.matches(&find).count();
            if matches == 0 {
                return Ok((text::TEXT_NOT_FOUND.get(), false));
            }
            check_size(original.len(), find.len(), replacement.len(), matches)?;
            select(source, 0, -1);
            insert(source, &original.replace(&find, &replacement));
            return Ok((text::ALL_REPLACED.get(), true));
        }
        let selection = selection(source);
        let needle = win::wide(&find);
        let changed = selection.start < selection.end
            && find_range(source, &needle, selection.start, selection.end) == Some(selection);
        if changed {
            let original = edit_text(source, MAX_SOURCE)?;
            check_size(original.len(), find.len(), replacement.len(), 1)?;
            insert(source, &replacement);
        }
        let status = find_next(source, &find);
        Ok((
            if changed {
                text::TEXT_REPLACED.get()
            } else {
                status
            },
            changed,
        ))
    }
}

impl Drop for Search {
    fn drop(&mut self) {
        if self.handle != 0 {
            unsafe { win::DestroyWindow(self.handle) };
        }
    }
}

unsafe extern "system" fn style_dialog(hwnd: Handle, msg: u32, _: usize, _: isize) -> isize {
    if msg == 0x0110 {
        // IDOK is the native Find Next button.
        theme::style_native_dialog(hwnd, 1);
    }
    0
}

fn field(buffer: &[u16]) -> String {
    let end = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..end])
}

fn check_size(size: usize, needle: usize, replacement: usize, matches: usize) -> Result<()> {
    if size.saturating_sub(needle * matches) + replacement * matches > MAX_SOURCE {
        return Err(text::REPLACE_TOO_LARGE.get().into());
    }
    Ok(())
}

#[repr(C)]
#[derive(Default, PartialEq, Eq)]
struct Range {
    start: i32,
    end: i32,
}

fn selection(source: Handle) -> Range {
    let mut range = Range::default();
    send(source, 0x0434, 0, ptr::addr_of_mut!(range) as isize);
    range
}

fn find_range(source: Handle, needle: &[u16], start: i32, end: i32) -> Option<Range> {
    #[repr(C)]
    struct FindText {
        range: Range,
        needle: *const u16,
        found: Range,
    }
    let mut find = FindText {
        range: Range { start, end },
        needle: needle.as_ptr(),
        found: Range::default(),
    };
    let flags =
        FR_DOWN | FR_MATCHCASE | FR_MATCH_DIACRITICS | FR_MATCH_KASHIDA | FR_MATCH_ALEF_HAMZA;
    (send(
        source,
        0x047c,
        flags as usize,
        ptr::addr_of_mut!(find) as isize,
    ) >= 0)
        .then_some(find.found)
}

fn select(source: Handle, start: i32, end: i32) {
    send(source, EM_SETSEL, start as usize, end as isize);
}

fn insert(source: Handle, value: &str) {
    send(source, EM_REPLACESEL, 1, win::wide(value).as_ptr() as isize);
}

fn find_next(source: Handle, value: &str) -> &'static str {
    if value.is_empty() {
        return "";
    }
    let needle = win::wide(value);
    let selected = selection(source);
    let found = find_range(source, &needle, selected.end, -1).or_else(|| {
        (selected.end > 0)
            .then(|| find_range(source, &needle, 0, -1))
            .flatten()
    });
    if let Some(range) = found {
        select(source, range.start, range.end);
        send(source, 0x00b7, 0, 0);
        ""
    } else {
        text::TEXT_NOT_FOUND.get()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::{create, set_text};

    #[test]
    fn rich_edit_search_wraps_past_64k_and_preserves_undo() {
        let library = unsafe { win::LoadLibraryExW(win::wide("msftedit.dll").as_ptr(), 0, 0x800) };
        assert_ne!(library, 0);
        let source = create(0, "RICHEDIT50W", "", 4, 0).unwrap();
        send(source, 0x0435, 0, MAX_SOURCE as isize);
        let original = format!("кот\r\n{}😀кот", "x".repeat(70_000));
        set_text(source, &original);
        select(source, 3, 3);
        assert_eq!(find_next(source, "кот"), "");
        assert_eq!(selection(source).start, 70_006);
        let range = selection(source);
        assert!(find_range(source, &win::wide("кот"), range.start, range.end) == Some(range));
        assert_eq!(find_next(source, "кот"), "");
        assert_eq!(selection(source).start, 0);
        assert_eq!(find_next(source, "КОТ"), "Text not found.");
        insert(source, "пёс");
        assert!(edit_text(source, MAX_SOURCE).unwrap().starts_with("пёс"));
        assert_ne!(send(source, 0x00c7, 0, 0), 0);
        assert!(edit_text(source, MAX_SOURCE).unwrap().starts_with("кот"));
        unsafe { win::DestroyWindow(source) };
    }
}
