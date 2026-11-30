use crate::{
    language::Result,
    localization::text,
    win::{self, Handle, Rect},
};
use std::{path::Path, ptr, sync::OnceLock};

pub(crate) const WS_VISIBLE: u32 = 0x10000000;
pub(crate) const WS_CHILD: u32 = 0x40000000;
pub(crate) const WS_TABSTOP: u32 = 0x00010000;
pub(crate) const WS_BORDER: u32 = 0x00800000;
pub(crate) const WS_VSCROLL: u32 = 0x00200000;
pub(crate) const WS_HSCROLL: u32 = 0x00100000;
pub(crate) const WS_CLIPCHILDREN: u32 = 0x02000000;
pub(crate) const WS_OVERLAPPED: u32 = 0x00cf0000;
pub(crate) const EM_REPLACESEL: u32 = 0x00c2;
pub(crate) const EM_SETREADONLY: u32 = 0x00cf;
pub(crate) const EM_SETSEL: u32 = 0x00b1;
pub(crate) const EM_UNDO: u32 = 0x00c7;
pub(crate) const EM_EMPTYUNDOBUFFER: u32 = 0x00cd;
pub(crate) const EM_STOPGROUPTYPING: u32 = 0x0458;
pub(crate) const WM_SETFONT: u32 = 0x0030;
pub(crate) const WM_SETICON: u32 = 0x0080;
pub(crate) const APP_ICON_RESOURCE: u16 = 1;
pub(crate) const SM_CXSMICON: i32 = 49;
pub(crate) const SM_CYSMICON: i32 = 50;
pub(crate) const ICON_SMALL: usize = 0;
pub(crate) const IMAGE_ICON: u32 = 1;
pub(crate) const RDW_INVALIDATE: u32 = 0x0001;
pub(crate) const RDW_ERASE: u32 = 0x0004;
pub(crate) const RDW_ALLCHILDREN: u32 = 0x0080;

#[link(name = "user32")]
unsafe extern "system" {
    fn MonitorFromWindow(window: Handle, flags: u32) -> Handle;
    fn MonitorFromPoint(point: win::Point, flags: u32) -> Handle;
    fn GetMonitorInfoW(monitor: Handle, info: *mut MonitorInfo) -> i32;
}

#[repr(C)]
pub(crate) struct MonitorInfo {
    size: u32,
    pub(crate) bounds: Rect,
    pub(crate) work: Rect,
    flags: u32,
}

pub(crate) fn module() -> Handle {
    unsafe { win::GetModuleHandleW(ptr::null()) }
}

pub(crate) fn send(h: Handle, m: u32, w: usize, l: isize) -> isize {
    unsafe { win::SendMessageW(h, m, w, l) }
}

pub(crate) fn set_text(h: Handle, text: &str) {
    unsafe {
        win::SetWindowTextW(h, win::wide(text).as_ptr());
    }
}

pub(crate) fn edit_text(h: Handle, maximum: usize) -> Result<String> {
    let len = unsafe { win::GetWindowTextLengthW(h) }.max(0) as usize;
    if len > maximum {
        return Err(text::TEXT_TOO_LARGE.get().into());
    }
    let mut buf = vec![0u16; len + 1];
    let count =
        unsafe { win::GetWindowTextW(h, buf.as_mut_ptr(), buf.len() as i32) }.max(0) as usize;
    Ok(String::from_utf16_lossy(&buf[..count]))
}

pub(crate) fn font(h: Handle, fixed: bool) {
    let n = if fixed { 16 } else { 17 };
    send(h, WM_SETFONT, unsafe { win::GetStockObject(n) } as usize, 1);
}

pub(crate) fn create(
    parent: Handle,
    class: &str,
    text: &str,
    style: u32,
    id: u16,
) -> Result<Handle> {
    let h = unsafe {
        win::CreateWindowExW(
            0,
            win::wide(class).as_ptr(),
            win::wide(text).as_ptr(),
            style,
            0,
            0,
            100,
            24,
            parent,
            id as Handle,
            module(),
            ptr::null_mut(),
        )
    };
    win::require(h != 0, class)?;
    Ok(h)
}

pub(crate) fn child(
    parent: Handle,
    class: &str,
    text: &str,
    style: u32,
    id: u16,
) -> Result<Handle> {
    let h = create(parent, class, text, WS_CHILD | WS_VISIBLE | style, id)?;
    font(h, false);
    Ok(h)
}

pub(crate) fn position(h: Handle, x: i32, y: i32, w: i32, height: i32) {
    unsafe {
        win::MoveWindow(h, x, y, w.max(0), height.max(0), 1);
    }
}

pub(crate) fn register(
    name: &str,
    procedure: win::WndProc,
    color: Handle,
    style: u32,
) -> Result<()> {
    let w = win::wide(name);
    let wc = win::WndClass {
        style,
        procedure,
        class_extra: 0,
        window_extra: 0,
        module: module(),
        icon: unsafe { win::LoadIconW(module(), APP_ICON_RESOURCE as *const u16) },
        cursor: unsafe { win::LoadCursorW(0, 32512 as *const u16) },
        background: color,
        menu: ptr::null(),
        name: w.as_ptr(),
    };
    let atom = unsafe { win::RegisterClassW(&wc) };
    if atom != 0 || std::io::Error::last_os_error().raw_os_error() == Some(1410) {
        Ok(())
    } else {
        win::require(false, "RegisterClassW")
    }
}

pub(crate) fn monitor_info(owner: Handle) -> Option<MonitorInfo> {
    let mut info = MonitorInfo {
        size: std::mem::size_of::<MonitorInfo>() as u32,
        bounds: Rect::default(),
        work: Rect::default(),
        flags: 0,
    };
    unsafe {
        let monitor = if owner != 0 {
            MonitorFromWindow(owner, 2)
        } else {
            MonitorFromPoint(win::Point::default(), 1)
        };
        if monitor != 0 && GetMonitorInfoW(monitor, &mut info) != 0 {
            return Some(info);
        }
    }
    None
}

pub(crate) fn work_area(owner: Handle) -> Rect {
    monitor_info(owner).map_or_else(win::desktop_area, |monitor| monitor.work)
}

pub(crate) fn top_window(
    class: &str,
    title: &str,
    owner: Handle,
    w: i32,
    h: i32,
    style: u32,
) -> Result<Handle> {
    let area = work_area(owner);
    let x = area.left + (area.width() - w) / 2;
    let y = area.top + (area.height() - h) / 2;
    let hwnd = unsafe {
        win::CreateWindowExW(
            0,
            win::wide(class).as_ptr(),
            win::wide(title).as_ptr(),
            style,
            x,
            y,
            w,
            h,
            owner,
            0,
            module(),
            ptr::null_mut(),
        )
    };
    win::require(hwnd != 0, class)?;
    // Keep the small icon for the lifetime of the process and bypass the shared icon cache.
    static SMALL_ICON: OnceLock<Handle> = OnceLock::new();
    let small_icon = *SMALL_ICON.get_or_init(|| unsafe {
        win::LoadImageW(
            module(),
            APP_ICON_RESOURCE as *const u16,
            IMAGE_ICON,
            win::GetSystemMetrics(SM_CXSMICON),
            win::GetSystemMetrics(SM_CYSMICON),
            0,
        )
    });
    if small_icon != 0 {
        send(hwnd, WM_SETICON, ICON_SMALL, small_icon);
    }
    Ok(hwnd)
}

pub(crate) fn file_dialog(
    owner: Handle,
    save: bool,
    current: Option<&Path>,
) -> Result<Option<std::path::PathBuf>> {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt};
    let mut buf = vec![0u16; 32768];
    if let Some(name) = current.and_then(Path::file_name) {
        use std::os::windows::ffi::OsStrExt;
        for (place, c) in buf.iter_mut().take(32767).zip(name.encode_wide()) {
            *place = c;
        }
    }
    let filter = win::wide(&format!(
        "{} (*.cms)\0*.cms\0{} (*.txt)\0*.txt\0{}\0*.*\0",
        text::CMS_FILES.get(),
        text::TEXT_FILES.get(),
        text::ALL_FILES.get()
    ));
    let text_file = current
        .and_then(Path::extension)
        .is_some_and(|ext| ext == "txt");
    let ext = win::wide(if text_file { "txt" } else { "cms" });
    let mut d = win::FileDialog {
        size: std::mem::size_of::<win::FileDialog>() as u32,
        owner,
        filter: filter.as_ptr(),
        index: if text_file { 2 } else { 1 },
        file: buf.as_mut_ptr(),
        max_file: buf.len() as u32,
        default_ext: ext.as_ptr(),
        flags: 0x80000 | 0x800 | 0x8 | if save { 2 } else { 0x1000 },
        ..win::FileDialog::default()
    };
    let ok = unsafe {
        if save {
            win::GetSaveFileNameW(&mut d)
        } else {
            win::GetOpenFileNameW(&mut d)
        }
    };
    if ok == 0 {
        let code = unsafe { win::CommDlgExtendedError() };
        if code != 0 {
            return Err(format!("{} ({code:#x})", text::FILE_DIALOG.get()));
        }
        return Ok(None);
    }
    let end = buf.iter().position(|&v| v == 0).unwrap_or(buf.len());
    Ok(Some(std::path::PathBuf::from(OsString::from_wide(
        &buf[..end],
    ))))
}
