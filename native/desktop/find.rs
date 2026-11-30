use super::{Handle, win};

struct Search<'a> {
    query: &'a str,
    prefix: bool,
    found: Handle,
}
pub(super) fn find_window(query: &str, prefix: bool) -> Handle {
    if query.is_empty() {
        return 0;
    }
    unsafe extern "system" fn callback(h: Handle, context: isize) -> i32 {
        let s = unsafe { &mut *(context as *mut Search<'_>) };
        let title = win::title(h).to_lowercase();
        if if s.prefix {
            title.starts_with(s.query)
        } else {
            title.contains(s.query)
        } {
            s.found = h;
            0
        } else {
            1
        }
    }
    let q = query.to_lowercase();
    let mut s = Search {
        query: &q,
        prefix,
        found: 0,
    };
    unsafe {
        win::EnumWindows(callback, (&mut s as *mut Search<'_>) as isize);
    }
    s.found
}
