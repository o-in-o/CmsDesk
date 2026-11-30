use crate::localization::text;
use crate::{language::Result, win};
use std::{ffi::c_void, path::Path, ptr};
#[repr(C)]
struct Startup {
    version: u32,
    callback: usize,
    no_thread: i32,
    no_codecs: i32,
}
#[repr(C)]
struct Guid(u32, u16, u16, [u8; 8]);
#[link(name = "gdiplus")]
unsafe extern "system" {
    fn GdiplusStartup(token: *mut usize, settings: *const Startup, out: *mut c_void) -> i32;
    fn GdiplusShutdown(token: usize);
    fn GdipCreateBitmapFromScan0(
        width: i32,
        height: i32,
        stride: i32,
        format: i32,
        pixels: *mut u8,
        out: *mut isize,
    ) -> i32;
    fn GdipSaveImageToFile(
        image: isize,
        path: *const u16,
        encoder: *const Guid,
        params: *const c_void,
    ) -> i32;
    fn GdipDisposeImage(image: isize) -> i32;
}
pub fn save_jpeg(path: &Path, bmp: &[u8]) -> Result<()> {
    let n = |i| u32::from_le_bytes(bmp[i..i + 4].try_into().unwrap()) as usize;
    let (w, h) = (n(18), n(22));
    let stride = (w * 3 + 3) & !3;
    let mut pixels = Vec::with_capacity(stride * h);
    for row in bmp[54..].chunks_exact(stride).rev() {
        pixels.extend_from_slice(row);
    }
    let mut token = 0;
    let settings = Startup {
        version: 1,
        callback: 0,
        no_thread: 0,
        no_codecs: 1,
    };
    let start = unsafe { GdiplusStartup(&mut token, &settings, ptr::null_mut()) };
    if start != 0 {
        return Err(format!("GDI+: {start}"));
    }
    let mut bitmap = 0;
    let mut status = unsafe {
        GdipCreateBitmapFromScan0(
            w as i32,
            h as i32,
            stride as i32,
            0x21808,
            pixels.as_mut_ptr(),
            &mut bitmap,
        )
    };
    if status == 0 {
        const JPEG: Guid = Guid(
            0x557cf401,
            0x1a04,
            0x11d3,
            [0x9a, 0x73, 0, 0, 0xf8, 0x1e, 0xf3, 0x2e],
        );
        status = unsafe {
            let s = GdipSaveImageToFile(bitmap, win::wide_path(path).as_ptr(), &JPEG, ptr::null());
            GdipDisposeImage(bitmap);
            s
        };
    }
    unsafe {
        GdiplusShutdown(token);
    }
    if status == 0 {
        Ok(())
    } else {
        Err(text::JPEG_SAVE.with(status))
    }
}
