use super::dimensions;
use crate::{
    language::Result,
    localization::text,
    win::{self, Handle, Rect},
};
use std::ptr;

struct Dc(Handle);
impl Drop for Dc {
    fn drop(&mut self) {
        unsafe {
            win::DeleteDC(self.0);
        }
    }
}
struct Display(Handle, Handle);
impl Drop for Display {
    fn drop(&mut self) {
        unsafe {
            win::ReleaseDC(self.0, self.1);
        }
    }
}
struct Bitmap(Handle);
impl Drop for Bitmap {
    fn drop(&mut self) {
        unsafe {
            win::DeleteObject(self.0);
        }
    }
}
pub(super) fn capture_pixels(hwnd: Handle, area: Rect, pixels: &mut [u32]) -> Result<()> {
    let (w, h) = dimensions(area)?;
    if pixels.len() != w * h {
        return Err(text::GDI_BUFFER.get().into());
    }
    let display = Display(0, unsafe { win::GetDC(0) });
    win::require(display.1 != 0, "GetDC")?;
    let dc = Dc(unsafe { win::CreateCompatibleDC(display.1) });
    win::require(dc.0 != 0, "CreateCompatibleDC")?;
    let bmp = Bitmap(unsafe { win::CreateCompatibleBitmap(display.1, w as i32, h as i32) });
    win::require(bmp.0 != 0, "CreateCompatibleBitmap")?;
    let previous = unsafe { win::SelectObject(dc.0, bmp.0) };
    win::require(previous != 0 && previous != -1, "SelectObject")?;
    let ok = unsafe {
        let ok = if hwnd == 0 {
            win::BitBlt(
                dc.0, 0, 0, w as i32, h as i32, display.1, area.left, area.top, 0x40cc0020,
            )
        } else {
            win::PrintWindow(hwnd, dc.0, 1)
        };
        win::SelectObject(dc.0, previous);
        ok
    };
    win::require(ok != 0, if hwnd == 0 { "BitBlt" } else { "PrintWindow" })?;
    let mut info = win::BitmapInfo {
        size: 40,
        width: w as i32,
        height: -(h as i32),
        planes: 1,
        bits: 32,
        ..win::BitmapInfo::default()
    };
    let count = unsafe {
        win::GetDIBits(
            dc.0,
            bmp.0,
            0,
            h as u32,
            pixels.as_mut_ptr().cast(),
            ptr::addr_of_mut!(info),
            0,
        )
    };
    win::require(count == h as i32, "GetDIBits")?;
    Ok(())
}
