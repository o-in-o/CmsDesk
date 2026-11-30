use super::{Handle, Point, pid, title};

#[repr(C)]
#[derive(Default)]
struct CursorInfo {
    size: u32,
    flags: u32,
    handle: Handle,
    position: Point,
}

#[repr(C)]
struct Version {
    size: u32,
    major: u32,
    minor: u32,
    build: u32,
    platform: u32,
    csd: [u16; 128],
}

#[link(name = "user32")]
unsafe extern "system" {
    fn GetCursorInfo(info: *mut CursorInfo) -> i32;
    fn LoadCursorW(instance: Handle, name: *const u16) -> Handle;
}

#[link(name = "ntdll")]
unsafe extern "system" {
    fn RtlGetVersion(info: *mut Version) -> i32;
}

pub fn cursor_kind() -> Handle {
    let mut c = CursorInfo {
        size: std::mem::size_of::<CursorInfo>() as u32,
        ..CursorInfo::default()
    };
    unsafe {
        GetCursorInfo(&mut c);
    }
    (32512..=32651)
        .find(|id| unsafe { LoadCursorW(0, *id as *const u16) } == c.handle)
        .unwrap_or(0)
}

pub fn windows_version() -> String {
    let mut v = Version {
        size: std::mem::size_of::<Version>() as u32,
        major: 0,
        minor: 0,
        build: 0,
        platform: 0,
        csd: [0; 128],
    };
    unsafe {
        RtlGetVersion(&mut v);
    }
    format!("{}.{}.{}", v.major, v.minor, v.build)
}

pub fn visible_windows() -> Vec<(Handle, u32, String)> {
    unsafe extern "system" fn callback(h: Handle, args: isize) -> i32 {
        let found = unsafe { &mut *(args as *mut Vec<(Handle, u32, String)>) };
        if unsafe { super::IsWindowVisible(h) } != 0 {
            let title = title(h);
            if !title.is_empty() {
                found.push((h, pid(h).0, title));
            }
        }
        1
    }
    let mut list = Vec::new();
    unsafe {
        super::EnumWindows(callback, (&mut list as *mut Vec<_>) as isize);
    }
    list
}
