use crate::localization::text;
use crate::{
    language::Result,
    win::{self, Handle, Point},
};
use std::{cell::RefCell, time::Instant};
thread_local! {static ACTIVE:RefCell<Option<Recording>>=const{RefCell::new(None)};}
struct Recording {
    at: Instant,
    last: u64,
    record_move: bool,
    events: Vec<Event>,
    keys: [bool; 256],
    buttons: [Option<Point>; 3],
    mouse: Handle,
    key: Handle,
}
#[derive(Clone, Copy)]
enum Action {
    Move(Point),
    Button(usize, bool, Point),
    Wheel(i16),
    Key(u32, bool),
}
struct Event {
    since: u64,
    action: Action,
}
const CAP: usize = 25_000;
impl Recording {
    fn push(&mut self, action: Action) -> bool {
        if self.events.len() >= CAP {
            return false;
        }
        let now = self.at.elapsed().as_millis() as u64;
        if matches!(action, Action::Move(_)) && now - self.last < 12 {
            return false;
        }
        self.events.push(Event {
            since: now - self.last,
            action,
        });
        self.last = now;
        true
    }

    fn button(&mut self, button: usize, down: bool, point: Point, outside: bool) {
        if (if down {
            outside
        } else {
            self.buttons[button].is_some()
        }) && self.push(Action::Button(button, down, point))
        {
            self.buttons[button] = down.then_some(point);
        }
    }

    fn key(&mut self, key: u32, down: bool, outside: bool) {
        let index = key as usize;
        if (if down { outside } else { self.keys[index] }) && self.push(Action::Key(key, down)) {
            self.keys[index] = down;
        }
    }

    fn remove_shortcut_modifiers(&mut self) {
        while let Some(Event {
            action: Action::Key(key @ (17 | 18 | 162..=165), true),
            ..
        }) = self.events.last()
        {
            let key = *key;
            let event = self.events.pop().unwrap();
            self.last -= event.since;
            self.keys[key as usize] = self
                .events
                .iter()
                .rev()
                .find_map(|event| match event.action {
                    Action::Key(saved, down) if saved == key => Some(down),
                    _ => None,
                })
                .unwrap_or(false);
        }
    }
}
fn other(h: Handle) -> bool {
    let pid = win::pid(h).0;
    pid != 0 && pid != std::process::id()
}
unsafe extern "system" fn mouse(code: i32, w: usize, l: isize) -> isize {
    if code >= 0 && l != 0 {
        // The hook record is valid until this callback returns.
        let event = unsafe { &*(l as *const win::MouseHook) };
        if event.flags & 1 == 0 {
            let outside = other(unsafe { win::WindowFromPoint(event.point) });
            ACTIVE.with(|slot| {
                let Ok(mut slot) = slot.try_borrow_mut() else {
                    return;
                };
                let Some(s) = slot.as_mut() else {
                    return;
                };
                match w {
                    0x200
                        if s.record_move && (outside || s.buttons.iter().any(Option::is_some)) =>
                    {
                        s.push(Action::Move(event.point));
                    }
                    0x20a if outside => {
                        s.push(Action::Wheel((event.data >> 16) as i16));
                    }
                    0x201 | 0x202 | 0x204 | 0x205 | 0x207 | 0x208 => {
                        let button = (w - 0x201) / 3;
                        let down = matches!(w, 0x201 | 0x204 | 0x207);
                        s.button(button, down, event.point, outside);
                    }
                    _ => {}
                }
            });
        }
    }
    unsafe { win::CallNextHookEx(0, code, w, l) }
}
unsafe extern "system" fn key(code: i32, w: usize, l: isize) -> isize {
    if code >= 0 && l != 0 {
        let event = unsafe { &*(l as *const win::KeyHook) };
        if event.flags & 0x10 == 0 && event.vk < 255 {
            let down = matches!(w, 0x100 | 0x104);
            let outside = down && other(unsafe { win::GetForegroundWindow() });
            ACTIVE.with(|slot| {
                let Ok(mut slot) = slot.try_borrow_mut() else {
                    return;
                };
                let Some(s) = slot.as_mut() else {
                    return;
                };
                if matches!(event.vk, 0x77 | 0x7a)
                    && down
                    && unsafe { win::GetAsyncKeyState(17) < 0 && win::GetAsyncKeyState(18) < 0 }
                {
                    s.remove_shortcut_modifiers();
                    return;
                }
                s.key(event.vk, down, outside);
            });
        }
    }
    unsafe { win::CallNextHookEx(0, code, w, l) }
}
pub fn start(record_move: bool) -> Result<()> {
    let module = unsafe { win::GetModuleHandleW(std::ptr::null()) };
    let mouse = unsafe { win::SetWindowsHookExW(14, mouse, module, 0) };
    win::require(mouse != 0, text::RECORD_MOUSE.get())?;
    let key = unsafe { win::SetWindowsHookExW(13, key, module, 0) };
    if key == 0 {
        let err = win::require(false, text::RECORD_KEYBOARD.get());
        unsafe {
            win::UnhookWindowsHookEx(mouse);
        }
        return err;
    }
    ACTIVE.set(Some(Recording {
        at: Instant::now(),
        last: 0,
        record_move,
        events: Vec::new(),
        keys: [false; 256],
        buttons: [None; 3],
        mouse,
        key,
    }));
    Ok(())
}
pub fn full() -> bool {
    ACTIVE.with_borrow(|s| s.as_ref().is_some_and(|r| r.events.len() >= CAP))
}
pub fn finish() -> String {
    let Some(s) = ACTIVE.take() else {
        return String::new();
    };
    unsafe {
        win::UnhookWindowsHookEx(s.key);
        win::UnhookWindowsHookEx(s.mouse);
    }
    render(s)
}

fn render(s: Recording) -> String {
    use std::fmt::Write;
    let mut text = String::new();
    fn line(text: &mut String, a: Action) {
        match a {
            Action::Move(p) => writeln!(text, "MOVE({}, {})\r", p.x, p.y),
            Action::Button(b, down, p) => writeln!(
                text,
                "{}{}({}, {})\r",
                ['L', 'R', 'M'][b],
                if down { "DOWN" } else { "UP" },
                p.x,
                p.y
            ),
            Action::Wheel(delta) => writeln!(
                text,
                "WHEEL{}({})\r",
                if delta > 0 { "UP" } else { "DOWN" },
                (i32::from(delta).abs() / 120).max(1)
            ),
            Action::Key(k, down) => {
                writeln!(text, "KEY{}({k})\r", if down { "DOWN" } else { "UP" })
            }
        }
        .unwrap();
    }
    for event in s.events {
        if event.since > 0 {
            let _ = writeln!(text, "WAITMS({})\r", event.since);
        }
        line(&mut text, event.action);
    }
    for (k, down) in s.keys.into_iter().enumerate() {
        if down {
            line(&mut text, Action::Key(k as u32, false));
        }
    }
    for (b, p) in s.buttons.into_iter().enumerate() {
        if let Some(p) = p {
            line(&mut text, Action::Button(b, false, p));
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recording_limit_preserves_releases_for_the_events_actually_saved() {
        let mut recording = Recording {
            at: Instant::now(),
            last: 0,
            record_move: false,
            events: Vec::new(),
            keys: [false; 256],
            buttons: [None; 3],
            mouse: 0,
            key: 0,
        };
        recording.events.resize_with(CAP - 2, || Event {
            since: 0,
            action: Action::Wheel(120),
        });
        let point = Point { x: 10, y: 20 };
        recording.key(65, true, true);
        recording.button(0, true, point, true);
        recording.key(65, false, false);
        recording.button(0, false, point, false);
        recording.key(66, true, true);
        recording.button(1, true, point, true);
        let script = render(recording);
        assert!(script.ends_with("KEYUP(65)\r\nLUP(10, 20)\r\n"));
        assert!(!script.contains("KEYUP(66)"));
        assert!(!script.contains("RUP("));
        crate::language::compile(&script, std::path::Path::new("recording.cms")).unwrap();
    }
}
