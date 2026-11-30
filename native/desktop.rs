use crate::localization::text;
use crate::{
    dialogs,
    language::{Result, Value, flag},
    messages,
    screen::Frame,
    vm::{Argument, Control, Effect, Host},
    win::{self, Handle, Point, Rect},
};
use std::{
    io::Write,
    path::Path,
    ptr,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
fn number(n: i32) -> Value {
    Value::Number(f64::from(n))
}
fn handle_value(n: Handle) -> Value {
    Value::Number(n as f64)
}
fn hwnd(value: &Value) -> Result<Handle> {
    let n = value.number()?;
    if !(1.0..=9_007_199_254_740_991.0).contains(&n)
        || n.fract() != 0.0
        || unsafe { win::IsWindow(n as Handle) } == 0
    {
        return Err(text::INVALID_WINDOW.get().into());
    }
    Ok(n as Handle)
}

mod call;
mod clipboard;
mod find;
mod system;

pub struct Desktop {
    pub owner: Handle,
    output: Box<dyn Write>,
    target: Option<(Handle, u32, u32)>,
    position: Point,
    keys: [bool; 256],
    buttons: [bool; 3],
    frame: Option<Frame>,
}
impl Desktop {
    pub fn new(owner: Handle, output: Box<dyn Write>) -> Self {
        Self {
            owner,
            output,
            target: None,
            position: Point::default(),
            keys: [false; 256],
            buttons: [false; 3],
            frame: None,
        }
    }
    pub fn bind(&mut self, h: Handle, expected_pid: u32) -> Result<()> {
        let (pid, tid) = win::pid(h);
        if h != 0 && (tid == 0 || expected_pid != 0 && expected_pid != pid) {
            return Err(text::RESELECT_WINDOW.get().into());
        }
        self.release();
        self.target = (h != 0).then_some((h, pid, tid));
        self.position = Point::default();
        self.frame = None;
        Ok(())
    }
    pub fn target(&self) -> Result<Handle> {
        match self.target {
            Some((h, pid, thread)) if win::pid(h) == (pid, thread) => Ok(h),
            Some(_) => Err(text::BOUND_WINDOW_CLOSED.get().into()),
            None => Ok(0),
        }
    }
    fn area(&self) -> Result<Rect> {
        let h = self.target()?;
        if h == 0 {
            Ok(win::desktop_area())
        } else {
            win::rect(h, true)
        }
    }
    fn synthetic(input: win::Input) -> Result<()> {
        win::require(
            unsafe { win::SendInput(1, &input, std::mem::size_of::<win::Input>() as i32) } == 1,
            "SendInput",
        )
    }
    fn mouse(flags: u32, x: i32, y: i32, data: u32) -> Result<()> {
        Self::synthetic(win::Input {
            kind: 0,
            data: win::InputData {
                mouse: win::MouseInput {
                    x,
                    y,
                    data,
                    flags,
                    time: 0,
                    extra: 0,
                },
            },
        })
    }
    fn post(&self, msg: u32, w: usize, l: isize) -> Result<()> {
        win::require(
            unsafe { win::PostMessageW(self.target()?, msg, w, l) } != 0,
            "PostMessage",
        )
    }
    fn packed(p: Point) -> Result<isize> {
        let x = i16::try_from(p.x).map_err(|_| text::MESSAGE_XRANGE.get())?;
        let y = i16::try_from(p.y).map_err(|_| text::MESSAGE_YRANGE.get())?;
        Ok(((x as u16 as u32) | (y as u16 as u32) << 16) as isize)
    }
    fn mask(&self) -> usize {
        usize::from(self.buttons[0])
            | usize::from(self.buttons[1]) << 1
            | usize::from(self.buttons[2]) << 4
            | usize::from(self.keys[16] || self.keys[160] || self.keys[161]) << 2
            | usize::from(self.keys[17] || self.keys[162] || self.keys[163]) << 3
    }
    fn move_to(&mut self, p: Point) -> Result<()> {
        if self.target()? == 0 {
            win::require(unsafe { win::SetCursorPos(p.x, p.y) } != 0, "SetCursorPos")?;
        } else {
            self.post(0x200, self.mask(), Self::packed(p)?)?;
        }
        self.position = p;
        Ok(())
    }
    fn mouse_button(&mut self, b: usize, down: bool) -> Result<()> {
        let (base, flags, mask) = [(0x201, 2, 1), (0x204, 8, 2), (0x207, 32, 16)][b];
        if self.target()? == 0 {
            Self::mouse(if down { flags } else { flags << 1 }, 0, 0, 0)?;
        } else {
            let w = if down {
                self.mask() | mask
            } else {
                self.mask() & !mask
            };
            self.post(base + u32::from(!down), w, Self::packed(self.position)?)?;
        }
        self.buttons[b] = down;
        Ok(())
    }
    fn key(&mut self, key: i32, down: bool) -> Result<()> {
        if !(1..=254).contains(&key) {
            return Err(text::KEY_RANGE.get().into());
        }
        let extended = matches!(key, 33..=40 | 45 | 46 | 91 | 92 | 111 | 163 | 165);
        if self.target()? == 0 {
            Self::synthetic(win::Input {
                kind: 1,
                data: win::InputData {
                    key: win::KeyInput {
                        vk: key as u16,
                        scan: 0,
                        flags: u32::from(extended) | if down { 0 } else { 2 },
                        time: 0,
                        extra: 0,
                    },
                },
            })?;
        } else {
            let scan = unsafe { win::MapVirtualKeyW(key as u32, 0) };
            let l = 1 | scan << 16 | u32::from(extended) << 24 | if down { 0 } else { 0xc0000000 };
            self.post(if down { 0x100 } else { 0x101 }, key as usize, l as isize)?;
        }
        self.keys[key as usize] = down;
        Ok(())
    }
    fn release(&mut self) {
        for k in 1..255 {
            if self.keys[k] {
                let _ = self.key(k as i32, false);
            }
        }
        for b in 0..3 {
            if self.buttons[b] {
                let _ = self.mouse_button(b, false);
            }
        }
        self.keys.fill(false);
        self.buttons.fill(false);
    }
}
impl Drop for Desktop {
    fn drop(&mut self) {
        self.release();
    }
}
