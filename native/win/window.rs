use super::*;
use crate::language::MAX_TEXT;
use crate::localization::text;

pub(crate) fn text_message(hwnd: Handle, message: u32, w: usize, l: isize) -> Result<isize> {
    let (process, thread) = pid(hwnd);
    if thread == 0 {
        return Err(text::CONTROL_CLOSED.get().into());
    }
    if process == std::process::id() && thread != unsafe { GetCurrentThreadId() } {
        return Err(text::CONTROL_OTHER_THREAD.get().into());
    }
    let mut result = 0;
    // Windows marshals these system messages across process boundaries.
    if unsafe { SendMessageTimeoutW(hwnd, message, w, l, 0x23, 250, &mut result) } == 0 {
        return Err(text::CONTROL_TIMEOUT.get().into());
    }
    Ok(result as isize)
}

pub fn control_text(hwnd: Handle) -> Result<String> {
    let estimate = text_message(hwnd, 0x000e, 0, 0)?;
    if !(0..=MAX_TEXT as isize).contains(&estimate) {
        return Err(text::CONTROL_TEXT_RANGE.get().into());
    }
    let mut size = (estimate as usize + 2).max(256);
    for _ in 0..2 {
        let mut buffer = vec![0u16; size];
        let copied = text_message(hwnd, 0x000d, size, buffer.as_mut_ptr() as isize)?;
        if copied < 0 || copied as usize >= size {
            return Err(text::CONTROL_TEXT_INVALID.get().into());
        }
        let copied = copied as usize;
        if copied + 1 < size {
            return Ok(String::from_utf16_lossy(&buffer[..copied]));
        }
        if size == MAX_TEXT + 2 {
            return Err(text::CONTROL_TEXT_LIMIT.get().into());
        }
        size = MAX_TEXT + 2;
    }
    Err(text::CONTROL_TEXT_CHANGED.get().into())
}

pub fn set_control_text(hwnd: Handle, text: &str) -> Result<()> {
    if text.contains('\0') {
        return Err(text::CONTROL_TEXT_NUL.get().into());
    }
    let text = wide(text);
    if text_message(hwnd, 0x000c, 0, text.as_ptr() as isize)? <= 0 {
        return Err(text::CONTROL_TEXT_REJECTED.get().into());
    }
    Ok(())
}

pub fn rect(hwnd: Handle, client: bool) -> Result<Rect> {
    let mut r = Rect::default();
    require(
        unsafe {
            if client {
                GetClientRect(hwnd, &mut r)
            } else {
                GetWindowRect(hwnd, &mut r)
            }
        } != 0,
        if client {
            "GetClientRect"
        } else {
            "GetWindowRect"
        },
    )?;
    Ok(r)
}

pub fn desktop_area() -> Rect {
    unsafe {
        let left = GetSystemMetrics(76);
        let top = GetSystemMetrics(77);
        Rect {
            left,
            top,
            right: left + GetSystemMetrics(78),
            bottom: top + GetSystemMetrics(79),
        }
    }
}

pub fn box_message(owner: Handle, text: &str, caption: &str, flags: u32) -> i32 {
    unsafe { MessageBoxW(owner, wide(text).as_ptr(), wide(caption).as_ptr(), flags) }
}

pub fn activate_console() {
    unsafe {
        if GetStdHandle((-11i32) as u32) == 0 {
            AttachConsole(u32::MAX);
        }
    }
}

pub fn title(hwnd: Handle) -> String {
    let mut s = [0u16; 4096];
    let n = unsafe { GetWindowTextW(hwnd, s.as_mut_ptr(), s.len() as i32) }.max(0) as usize;
    String::from_utf16_lossy(&s[..n])
}
