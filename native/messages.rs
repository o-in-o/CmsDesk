use crate::{
    language::Result,
    win::{self, Handle},
};
use std::cell::Cell;

const WM_USER: u32 = 0x0400;
const READ_INBOX: u32 = 0x8351;
const SNAPSHOT: usize = 0;
const READ_WPARAM: usize = 1;
const READ_LPARAM: usize = 2;
const MAX_INTEGER: isize = (1 << 53) - 1;

#[derive(Clone, Copy, Default)]
struct Inbox {
    latest: (isize, isize),
    snapshot: (isize, isize),
    fresh: bool,
}

thread_local! {
    static INBOX: Cell<Option<Inbox>> = const { Cell::new(None) };
}

pub fn set_active(active: bool) {
    INBOX.set(active.then(Inbox::default));
}

pub fn handle(message: u32, w: usize, l: isize) -> Option<isize> {
    if message != WM_USER && message != READ_INBOX {
        return None;
    }
    Some(INBOX.with(|inbox| {
        let Some(mut state) = inbox.get() else {
            return 0;
        };
        let result = match (message, w) {
            (WM_USER, _) => {
                state.latest = (w as isize, l);
                state.fresh = true;
                0
            }
            (READ_INBOX, SNAPSHOT) => {
                // Capture both parameters before a subsequent WM_USER can arrive.
                state.snapshot = state.latest;
                isize::from(std::mem::take(&mut state.fresh))
            }
            (READ_INBOX, READ_WPARAM) => return state.snapshot.0,
            (READ_INBOX, READ_LPARAM) => return state.snapshot.1,
            _ => return 0,
        };
        inbox.set(Some(state));
        result
    }))
}

pub fn read(owner: Handle) -> Result<[f64; 3]> {
    if owner == 0 {
        return Ok([0.0; 3]);
    }
    let fresh = send_now(owner, READ_INBOX, SNAPSHOT, 0)?;
    let w = send_now(owner, READ_INBOX, READ_WPARAM, 0)?;
    let l = send_now(owner, READ_INBOX, READ_LPARAM, 0)?;
    let range = -MAX_INTEGER..=MAX_INTEGER;
    if !range.contains(&w) || !range.contains(&l) {
        return Err("Параметр сообщения не помещается в целое число CMS.".into());
    }
    Ok([w as f64, l as f64, fresh as f64])
}

pub fn send(target: Handle, owner: Handle, post: bool, message: f64, w: f64, l: f64) -> Result<()> {
    let validate_int = |n: f64| n.fract() == 0.0 && n.abs() <= MAX_INTEGER as f64;
    if !validate_int(message) || !(0.0..=65535.0).contains(&message) {
        return Err("Номер сообщения должен быть целым числом от 0 до 65535.".into());
    }
    if !validate_int(w) || !validate_int(l) {
        return Err("Параметры сообщения должны быть точными целыми числами CMS.".into());
    }
    let message = message as u32;
    // Only scalar system messages are supported. Custom messages use their own contract.
    let scalar =
        matches!(message, 0 | 0x10 | 0x100..=0x109 | 0x111 | 0x112 | 0x200..=0x20e | 0x312);
    if !(scalar || message >= WM_USER) {
        return Err("Системное сообщение не поддерживает числовую передачу в CmsDesk.".into());
    }
    if message == READ_INBOX && target == owner
        || message >= WM_USER
            && owner != 0
            && target != owner
            && win::pid(target).0 == win::pid(owner).0
    {
        return Err("Сообщение зарезервировано для внутренних окон CmsDesk.".into());
    }
    let (w, l) = (w as isize as usize, l as isize);
    if post {
        win::require(
            unsafe { win::PostMessageW(target, message, w, l) } != 0,
            "PostMessageW",
        )
    } else {
        send_now(target, message, w, l).map(|_| ())
    }
}

fn send_now(window: Handle, message: u32, w: usize, l: isize) -> Result<isize> {
    let mut result = 0;
    let sent = unsafe { win::SendMessageTimeoutW(window, message, w, l, 0x23, 200, &mut result) };
    if sent == 0 {
        return Err("SendMessageTimeoutW: окно недоступно или не ответило за 200 мс.".into());
    }
    Ok(result as isize)
}
