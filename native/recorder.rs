use crate::localization::text;
use crate::{
    language::Result,
    win::{self, Handle, Point},
};
use anchor::{Anchors, Place, Step};
use std::{cell::RefCell, time::Instant};

mod anchor;
mod render;

thread_local! {static ACTIVE:RefCell<Option<Recording>>=const{RefCell::new(None)};}
struct Recording {
    at: Instant,
    last: u64,
    record_move: bool,
    events: Vec<Event>,
    keys: [bool; 256],
    buttons: [Option<Place>; 3],
    anchors: Anchors,
    mouse: Handle,
    key: Handle,
}
#[derive(Clone, Copy)]
enum Action {
    Move(Place),
    Button(usize, bool, Place),
    Wheel(i16),
    Key(u32, bool),
}
struct Event {
    since: u64,
    /// Window lookup the script runs before this event, if the window changed.
    step: Option<Step>,
    action: Action,
}
const CAP: usize = 25_000;
impl Recording {
    fn elapsed(&self) -> u64 {
        self.at.elapsed().as_millis() as u64
    }

    fn accepts(&self, movement: bool) -> bool {
        self.events.len() < CAP && !(movement && self.elapsed() - self.last < 12)
    }

    fn push(&mut self, step: Option<Step>, action: Action) -> bool {
        if !self.accepts(matches!(action, Action::Move(_))) {
            return false;
        }
        let now = self.elapsed();
        self.events.push(Event {
            since: now - self.last,
            step,
            action,
        });
        self.last = now;
        true
    }

    /// Places a pointer event that is about to be saved. Returns `None` when the
    /// event would be dropped, so window tracking only follows saved events.
    fn pointer(
        &mut self,
        point: Point,
        under: Handle,
        movement: bool,
    ) -> Option<(Option<Step>, Place)> {
        if !self.accepts(movement) {
            return None;
        }
        let held = self.buttons.iter().any(Option::is_some);
        Some(self.anchors.place(point, under, held))
    }

    fn button(&mut self, button: usize, down: bool, step: Option<Step>, place: Place) {
        if self.push(step, Action::Button(button, down, place)) {
            self.buttons[button] = down.then_some(place);
        }
    }

    fn key(&mut self, key: u32, down: bool, outside: bool) {
        let index = key as usize;
        if (if down { outside } else { self.keys[index] })
            && self.push(None, Action::Key(key, down))
        {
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
            let under = unsafe { win::WindowFromPoint(event.point) };
            let outside = other(under);
            ACTIVE.with(|slot| {
                let Ok(mut slot) = slot.try_borrow_mut() else {
                    return;
                };
                let Some(s) = slot.as_mut() else {
                    return;
                };
                let held = s.buttons.iter().any(Option::is_some);
                match w {
                    0x200 if s.record_move && (outside || held) => {
                        if let Some((step, place)) = s.pointer(event.point, under, true) {
                            s.push(step, Action::Move(place));
                        }
                    }
                    0x20a if outside => {
                        s.push(None, Action::Wheel((event.data >> 16) as i16));
                    }
                    0x201 | 0x202 | 0x204 | 0x205 | 0x207 | 0x208 => {
                        let button = (w - 0x201) / 3;
                        let down = matches!(w, 0x201 | 0x204 | 0x207);
                        let saved = if down {
                            outside
                        } else {
                            s.buttons[button].is_some()
                        };
                        if let Some((step, place)) = saved
                            .then(|| s.pointer(event.point, under, false))
                            .flatten()
                        {
                            s.button(button, down, step, place);
                        }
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
/// Starts recording. With `relative` set, pointer positions are saved as offsets
/// from the window under the pointer, which the script finds again by its title.
pub fn start(record_move: bool, relative: bool) -> Result<()> {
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
        anchors: Anchors::new(relative),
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
    render::render(s)
}
