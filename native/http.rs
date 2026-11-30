use crate::localization::text;
use crate::{
    language::{MAX_TEXT, Result},
    vm::Control,
    win::{self, Handle},
};
use std::{ffi::c_void, ptr};
#[link(name = "winhttp")]
unsafe extern "system" {
    fn WinHttpOpen(
        agent: *const u16,
        access: u32,
        proxy: *const u16,
        bypass: *const u16,
        flags: u32,
    ) -> Handle;
    fn WinHttpConnect(session: Handle, host: *const u16, port: u16, reserved: u32) -> Handle;
    fn WinHttpOpenRequest(
        connect: Handle,
        verb: *const u16,
        object: *const u16,
        version: *const u16,
        referrer: *const u16,
        accept: *const *const u16,
        flags: u32,
    ) -> Handle;
    fn WinHttpSetTimeouts(
        handle: Handle,
        resolve: i32,
        connect: i32,
        send: i32,
        receive: i32,
    ) -> i32;
    fn WinHttpSendRequest(
        req: Handle,
        headers: *const u16,
        len: u32,
        data: *const c_void,
        n: u32,
        total: u32,
        context: usize,
    ) -> i32;
    fn WinHttpReceiveResponse(req: Handle, reserved: *mut c_void) -> i32;
    fn WinHttpQueryHeaders(
        req: Handle,
        level: u32,
        name: *const u16,
        value: *mut c_void,
        len: *mut u32,
        index: *mut u32,
    ) -> i32;
    fn WinHttpReadData(req: Handle, data: *mut c_void, len: u32, read: *mut u32) -> i32;
    fn WinHttpCloseHandle(handle: Handle) -> i32;
}
struct Http(Handle);
impl Http {
    fn new(h: Handle, label: &str) -> Result<Self> {
        win::require(h != 0, label)?;
        Ok(Self(h))
    }
}
impl Drop for Http {
    fn drop(&mut self) {
        unsafe {
            WinHttpCloseHandle(self.0);
        }
    }
}
pub fn get(url: &str, headers: &[String], control: &Control) -> Result<String> {
    let (scheme, rest) = url.split_once("://").ok_or(text::EXPECTED_URL.get())?;
    let secure = match scheme.to_ascii_lowercase().as_str() {
        "http" => false,
        "https" => true,
        _ => return Err(text::HTTP_SCHEMES.get().into()),
    };
    let rest = rest.split('#').next().unwrap_or(rest);
    let split = rest.find(['/', '?']).unwrap_or(rest.len());
    let (authority, path) = rest.split_at(split);
    if authority.is_empty() || authority.contains(['@', '\0']) || path.contains('\0') {
        return Err(text::INVALID_URL.get().into());
    }
    let default_port = if secure { 443 } else { 80 };
    let (host, port) = if let Some(inner) = authority.strip_prefix('[') {
        let (host, suffix) = inner.split_once(']').ok_or(text::INVALID_IPV6.get())?;
        let port = if suffix.is_empty() {
            default_port
        } else {
            suffix
                .strip_prefix(':')
                .ok_or(text::INVALID_PORT.get())?
                .parse()
                .map_err(|_| text::INVALID_PORT.get())?
        };
        (host, port)
    } else if let Some((host, port)) = authority.rsplit_once(':') {
        (host, port.parse().map_err(|_| text::INVALID_PORT.get())?)
    } else {
        (authority, default_port)
    };
    let path = if path.starts_with('/') {
        path.to_owned()
    } else {
        format!("/{path}")
    };
    let mut header = String::new();
    for row in headers {
        if !row.contains(':') || row.contains(['\r', '\n', '\0']) {
            return Err(text::INVALID_HTTP_HEADER.get().into());
        }
        header.push_str(row);
        header.push_str("\r\n");
    }
    let header = win::wide(&header);
    let session = Http::new(
        unsafe {
            WinHttpOpen(
                win::wide("CmsDesk").as_ptr(),
                4,
                ptr::null(),
                ptr::null(),
                0,
            )
        },
        "WinHttpOpen",
    )?;
    win::require(
        unsafe { WinHttpSetTimeouts(session.0, 3000, 3000, 3000, 3000) } != 0,
        "WinHttpSetTimeouts",
    )?;
    let connect = Http::new(
        unsafe { WinHttpConnect(session.0, win::wide(host).as_ptr(), port, 0) },
        "WinHttpConnect",
    )?;
    let request = Http::new(
        unsafe {
            WinHttpOpenRequest(
                connect.0,
                win::wide("GET").as_ptr(),
                win::wide(&path).as_ptr(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
                if secure { 0x00800000 } else { 0 },
            )
        },
        "WinHttpOpenRequest",
    )?;
    win::require(
        unsafe {
            WinHttpSendRequest(
                request.0,
                header.as_ptr(),
                (header.len() - 1) as u32,
                ptr::null(),
                0,
                0,
                0,
            )
        } != 0,
        "HTTP GET",
    )?;
    win::require(
        unsafe { WinHttpReceiveResponse(request.0, ptr::null_mut()) } != 0,
        "HTTP GET",
    )?;
    let mut status = 0u32;
    let mut len = 4;
    win::require(
        unsafe {
            WinHttpQueryHeaders(
                request.0,
                19 | 0x20000000,
                ptr::null(),
                (&mut status as *mut u32).cast(),
                &mut len,
                ptr::null_mut(),
            )
        } != 0,
        text::HTTP_STATUS.get(),
    )?;
    if !(200..300).contains(&status) {
        return Err(format!("HTTP {status}"));
    }
    let mut all = Vec::new();
    let mut chunk = [0u8; 16384];
    loop {
        if control.stopped() {
            return Err(text::STOPPED.get().into());
        }
        let mut n = 0;
        win::require(
            unsafe {
                WinHttpReadData(
                    request.0,
                    chunk.as_mut_ptr().cast(),
                    chunk.len() as u32,
                    &mut n,
                )
            } != 0,
            "HTTP GET",
        )?;
        if n == 0 {
            break;
        }
        if all.len() + n as usize > MAX_TEXT {
            return Err(text::HTTP_SIZE.get().into());
        }
        all.extend_from_slice(&chunk[..n as usize]);
    }
    match String::from_utf8(all) {
        Ok(s) => Ok(s),
        Err(e) => win::decode_1251(e.as_bytes()),
    }
}
