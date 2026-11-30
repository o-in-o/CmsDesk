use super::*;

struct Clipboard;
impl Clipboard {
    fn open(owner: Handle) -> Result<Self> {
        win::require(unsafe { win::OpenClipboard(owner) } != 0, "OpenClipboard")?;
        Ok(Self)
    }
}
impl Drop for Clipboard {
    fn drop(&mut self) {
        unsafe {
            win::CloseClipboard();
        }
    }
}
pub(super) fn clipboard_get(owner: Handle) -> Result<String> {
    let _clip = Clipboard::open(owner)?;
    let m = unsafe { win::GetClipboardData(13) };
    if m == 0 {
        return Ok(String::new());
    }
    let len = (unsafe { win::GlobalSize(m) } / 2).min(crate::language::MAX_TEXT);
    let p = unsafe { win::GlobalLock(m) }.cast::<u16>();
    win::require(!p.is_null(), "GlobalLock")?;
    let buf = unsafe { std::slice::from_raw_parts(p, len) };
    let text = String::from_utf16_lossy(&buf[..buf.iter().position(|&c| c == 0).unwrap_or(len)]);
    unsafe {
        win::GlobalUnlock(m);
    }
    Ok(text)
}
pub(super) fn clipboard_set(owner: Handle, value: &str) -> Result<()> {
    let text = win::wide(value);
    let _clip = Clipboard::open(owner)?;
    let mem = unsafe { win::GlobalAlloc(2, text.len() * 2) };
    win::require(mem != 0, "GlobalAlloc")?;
    let result = (|| {
        let ptr = unsafe { win::GlobalLock(mem) }.cast::<u16>();
        win::require(!ptr.is_null(), "GlobalLock")?;
        unsafe {
            ptr.copy_from_nonoverlapping(text.as_ptr(), text.len());
            win::GlobalUnlock(mem);
        }
        win::require(unsafe { win::EmptyClipboard() } != 0, "EmptyClipboard")?;
        win::require(
            unsafe { win::SetClipboardData(13, mem) } != 0,
            "SetClipboardData",
        )
    })();
    if result.is_err() {
        unsafe {
            win::GlobalFree(mem);
        }
    }
    result
}
