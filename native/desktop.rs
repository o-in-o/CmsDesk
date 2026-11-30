use crate::{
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
        return Err("Окно закрыто или указан неверный HWND.".into());
    }
    Ok(n as Handle)
}
pub fn windows() -> Vec<(Handle, u32, String)> {
    unsafe extern "system" fn callback(h: Handle, args: isize) -> i32 {
        let found = unsafe { &mut *(args as *mut Vec<(Handle, u32, String)>) };
        if unsafe { win::IsWindowVisible(h) } != 0 {
            let title = win::title(h);
            if !title.is_empty() {
                found.push((h, win::pid(h).0, title));
            }
        }
        1
    }
    let mut list = Vec::new();
    unsafe {
        win::EnumWindows(callback, (&mut list as *mut Vec<_>) as isize);
    }
    list
}
struct Search<'a> {
    query: &'a str,
    prefix: bool,
    found: Handle,
}
fn find_window(query: &str, prefix: bool) -> Handle {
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
            return Err("Выбранное окно закрыто. Выберите его снова.".into());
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
            Some(_) => Err("Привязанное окно закрыто.".into()),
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
        let x = i16::try_from(p.x).map_err(|_| "X вне диапазона оконного сообщения.")?;
        let y = i16::try_from(p.y).map_err(|_| "Y вне диапазона оконного сообщения.")?;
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
            return Err("Код клавиши вне диапазона.".into());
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
impl Host for Desktop {
    fn system(&mut self, name: &str) -> Result<Value> {
        let integer = match name {
            "$_XMOUSE" | "$_YMOUSE" => {
                let p = if self.target()? == 0 {
                    win::cursor()?
                } else {
                    self.position
                };
                if name == "$_XMOUSE" { p.x } else { p.y }
            }
            "$_XMIN" => self.area()?.left,
            "$_XMAX" => self.area()?.right - 1,
            "$_YMIN" => self.area()?.top,
            "$_YMAX" => self.area()?.bottom - 1,
            "$_HWND" => return Ok(handle_value(self.target()?)),
            "$_HWND_SELF" => return Ok(handle_value(self.owner)),
            "$_MS" => return Ok(Value::Number(unsafe { win::GetTickCount64() } as f64)),
            "$_TIME_T" => {
                return Ok(Value::Number(
                    SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_secs() as f64,
                ));
            }
            "$_VER_SYS" => return Value::text(crate::gui::windows_version()),
            "$_CURSOR" => return Ok(handle_value(crate::gui::cursor_kind())),
            _ => {
                let mut now = win::SystemTime::default();
                unsafe {
                    win::GetLocalTime(&mut now);
                }
                i32::from(match name {
                    "$_TIME_H" => now.hour,
                    "$_TIME_M" => now.minute,
                    "$_TIME_S" => now.second,
                    "$_DATE_Y" => now.year,
                    "$_DATE_M" => now.month,
                    "$_DATE_D" => now.day,
                    "$_TIME_STR" => {
                        return Value::text(format!(
                            "{:02}:{:02}:{:02}",
                            now.hour, now.minute, now.second
                        ));
                    }
                    "$_DATE_STR" => {
                        return Value::text(format!(
                            "{:02}.{:02}.{}",
                            now.day, now.month, now.year
                        ));
                    }
                    _ => return Err(format!("Неизвестная системная переменная {name}.")),
                })
            }
        };
        Ok(number(integer))
    }
    fn notice(&mut self, kind: &str, message: &str) {
        let _ = crate::protocol::notice(&mut self.output, kind, message);
    }
    fn call(
        &mut self,
        name: &str,
        a: &[Argument],
        directory: &Path,
        control: &Control,
    ) -> Result<Effect> {
        let v = |i: usize| a[i].value();
        let int = |i: usize| v(i)?.integer();
        let text = |i: usize| Ok::<_, String>(v(i)?.to_string());
        let h = || hwnd(v(0)?);
        let pv = |i: usize| {
            Ok::<_, String>(Point {
                x: int(i)?,
                y: int(i + 1)?,
            })
        };
        let wait = |ms: i32| -> Result<()> {
            if ms < 0 {
                return Err("Отрицательная задержка.".into());
            }
            if !control.wait(Duration::from_millis(ms as u64)) {
                return Err("Остановлено.".into());
            }
            Ok(())
        };
        let value = match name {
            "MOVE" => {
                self.move_to(pv(0)?)?;
                Value::default()
            }
            "MOVER" => {
                if self.target()? != 0 {
                    return Err("MOVER в режиме привязки недоступен.".into());
                }
                Self::mouse(1, int(0)?, int(1)?, 0)?;
                Value::default()
            }
            "LCLICK" | "RCLICK" | "MCLICK" | "DBLCLICK" | "LDOWN" | "RDOWN" | "MDOWN" | "LUP"
            | "RUP" | "MUP" => {
                self.move_to(pv(0)?)?;
                let b = match name.as_bytes()[0] {
                    b'R' => 1,
                    b'M' => 2,
                    _ => 0,
                };
                if name.ends_with("CLICK") {
                    for _ in 0..if name == "DBLCLICK" { 2 } else { 1 } {
                        self.mouse_button(b, true)?;
                        wait(5)?;
                        self.mouse_button(b, false)?;
                    }
                } else {
                    self.mouse_button(b, name.ends_with("DOWN"))?;
                }
                Value::default()
            }
            "WHEELUP" | "WHEELDOWN" => {
                let factor = if a.is_empty() { 1 } else { int(0)? };
                let delta = factor
                    .checked_mul(if name == "WHEELUP" { 120 } else { -120 })
                    .ok_or("Слишком большой шаг колеса.")?;
                let target = self.target()?;
                if target == 0 {
                    Self::mouse(0x800, 0, 0, delta as u32)?;
                } else {
                    let mut p = self.position;
                    win::require(
                        unsafe { win::ClientToScreen(target, &mut p) } != 0,
                        "ClientToScreen",
                    )?;
                    let d = i16::try_from(delta).map_err(|_| "Слишком большой шаг колеса.")?;
                    self.post(
                        0x20a,
                        (usize::from(d as u16) << 16) | self.mask(),
                        Self::packed(p)?,
                    )?;
                }
                Value::default()
            }
            "KEYPRESS" | "KEYDOWN" | "KEYUP" => {
                let key = int(0)?;
                self.key(key, name != "KEYUP")?;
                if name == "KEYPRESS" {
                    wait(5)?;
                    self.key(key, false)?;
                }
                Value::default()
            }
            "KEYSTRING" => {
                let text = text(0)?;
                let ms = if a.len() == 2 { int(1)? } else { 0 };
                if ms < 0 {
                    return Err("Отрицательная задержка.".into());
                }
                for code in text.encode_utf16() {
                    if control.stopped() {
                        return Err("Остановлено.".into());
                    }
                    if self.target()? != 0 {
                        self.post(0x102, usize::from(code), 1)?;
                    } else {
                        let events = [4, 6].map(|flags| win::Input {
                            kind: 1,
                            data: win::InputData {
                                key: win::KeyInput {
                                    vk: 0,
                                    scan: code,
                                    flags,
                                    time: 0,
                                    extra: 0,
                                },
                            },
                        });
                        win::require(
                            unsafe {
                                win::SendInput(
                                    2,
                                    events.as_ptr(),
                                    std::mem::size_of::<win::Input>() as i32,
                                )
                            } == 2,
                            "SendInput",
                        )?;
                    }
                    if ms != 0 {
                        wait(ms)?;
                    }
                }
                Value::default()
            }
            "ISKEYDOWN" => flag(unsafe { win::GetAsyncKeyState(int(0)?) } < 0),
            "GETKEYSDOWN" => {
                let keys = (1..255)
                    .filter(|&k| unsafe { win::GetAsyncKeyState(k) } < 0)
                    .map(number)
                    .collect();
                return Ok(Effect {
                    array: Some((a[0].slot()?, keys)),
                    ..Effect::default()
                });
            }
            "WNDFIND" => handle_value(find_window(&text(0)?, a.len() == 2 && v(1)?.truth()?)),
            "WNDBUMP" | "WNDACTIVATE" => {
                let w = h()?;
                if unsafe { win::GetForegroundWindow() } != w
                    && unsafe { win::SetForegroundWindow(w) } == 0
                {
                    return Err("Windows не разрешила вывести окно на передний план.".into());
                }
                Value::default()
            }
            "WNDSTATE" => {
                let w = h()?;
                let state = int(1)?;
                if !(0..=1).contains(&state) {
                    return Err("Состояние окна должно быть 0 или 1.".into());
                }
                let iconic = unsafe { win::IsIconic(w) } != 0;
                if iconic == (state == 1) {
                    win::require(
                        unsafe { win::ShowWindowAsync(w, if state == 0 { 6 } else { 9 }) } != 0,
                        "ShowWindowAsync",
                    )?;
                }
                Value::default()
            }
            "WNDGETINFO" => {
                let r = win::rect(h()?, false)?;
                let outputs = [r.left, r.top, r.width(), r.height()]
                    .into_iter()
                    .enumerate()
                    .map(|(i, n)| Ok((a[i + 1].slot()?, number(n))))
                    .collect::<Result<_>>()?;
                return Ok(Effect {
                    outputs,
                    ..Effect::default()
                });
            }
            "WNDPOS" | "WNDSIZE" | "WNDSETINFO" => {
                let w = h()?;
                let (x, y, dx, dy, flags) = match name {
                    "WNDPOS" => (int(1)?, int(2)?, 0, 0, 0x15),
                    "WNDSIZE" => (0, 0, int(1)?, int(2)?, 0x16),
                    _ => (int(1)?, int(2)?, int(3)?, int(4)?, 0x14),
                };
                win::require(
                    unsafe { win::SetWindowPos(w, 0, x, y, dx, dy, flags) } != 0,
                    "SetWindowPos",
                )?;
                Value::default()
            }
            "GETMESSAGE" => {
                let values = messages::read(self.owner)?;
                let outputs = a
                    .iter()
                    .zip(values)
                    .map(|(arg, value)| Ok((arg.slot()?, Value::Number(value))))
                    .collect::<Result<_>>()?;
                return Ok(Effect {
                    outputs,
                    ..Effect::default()
                });
            }
            "SENDMESSAGE" | "POSTMESSAGE" => {
                messages::send(
                    h()?,
                    self.owner,
                    name == "POSTMESSAGE",
                    v(1)?.number()?,
                    v(2)?.number()?,
                    v(3)?.number()?,
                )?;
                Value::default()
            }
            "HGET" => handle_value(unsafe { win::WindowFromPoint(pv(0)?) }),
            "HSET" => {
                let dest = if int(1)? == 0 { 0 } else { h()? };
                self.bind(dest, 0)?;
                Value::default()
            }
            "HGETPID" => Value::Number(f64::from(win::pid(h()?).0)),
            "HGETTEXT" => {
                let handle = h()?;
                let mut s = [0u16; 4096];
                let mut returned = 0;
                if unsafe {
                    win::SendMessageTimeoutW(
                        handle,
                        0x000d,
                        s.len(),
                        s.as_mut_ptr() as isize,
                        2,
                        250,
                        &mut returned,
                    )
                } != 0
                {
                    Value::text(String::from_utf16_lossy(&s[..returned.min(s.len())]))?
                } else {
                    Value::text(win::title(handle))?
                }
            }
            "HSETTEXT" => {
                let handle = h()?;
                let title = win::wide(&text(1)?);
                let mut status = 0;
                win::require(
                    unsafe {
                        win::SendMessageTimeoutW(
                            handle,
                            0x000c,
                            0,
                            title.as_ptr() as isize,
                            2,
                            250,
                            &mut status,
                        )
                    } != 0
                        && status != 0,
                    "WM_SETTEXT",
                )?;
                Value::default()
            }
            "GETKBLAYOUT" => {
                number((unsafe { win::GetKeyboardLayout(win::pid(h()?).1) } & 65535) as i32)
            }
            "SETKBLAYOUT" => {
                let handle = h()?;
                let code = format!("{:08x}", int(1)? as u32);
                let layout = unsafe { win::LoadKeyboardLayoutW(win::wide(&code).as_ptr(), 0) };
                win::require(
                    layout != 0 && unsafe { win::PostMessageW(handle, 0x50, 0, layout) } != 0,
                    "SETKBLAYOUT",
                )?;
                Value::default()
            }
            "FROMCLIP" => return Ok(Effect::value(Value::text(clipboard_get(self.owner)?)?)),
            "TOCLIP" => {
                clipboard_set(self.owner, &text(0)?)?;
                Value::default()
            }
            "MSGBOX" | "DIALOGBOX" => {
                let opts = if name == "DIALOGBOX" {
                    int(1)?.clamp(0, 5) as u32
                        | if a.len() == 3 {
                            (int(2)?.clamp(0, 4) as u32) << 4
                        } else {
                            0
                        }
                } else {
                    0
                };
                number(win::box_message(0, &text(0)?, "CmsDesk", opts))
            }
            "INPUTBOX" => {
                let timeout = if a.len() == 3 {
                    (v(2)?.number()? * 1000.0).clamp(0.0, u32::MAX as f64) as u32
                } else {
                    5000
                };
                Value::text(crate::gui::script_input(
                    &text(0)?,
                    &text(1)?,
                    timeout,
                    control,
                )?)?
            }
            "RADIOBOX" => {
                let choices = (1..a.len()).map(text).collect::<Result<Vec<_>>>()?;
                number(crate::gui::script_choice(&text(0)?, &choices, control)?)
            }
            "HTTPGET" => {
                let url = text(0)?;
                let headers = (1..a.len()).map(text).collect::<Result<Vec<_>>>()?;
                Value::text(crate::http::get(&url, &headers, control)?)?
            }
            "EXECUTE" => {
                let file = text(0)?;
                let args = if a.len() == 2 {
                    text(1)?
                } else {
                    String::new()
                };
                let local = directory.join(&file);
                let f = if local.is_file() {
                    win::wide_path(&local)
                } else {
                    win::wide(&file)
                };
                let result = unsafe {
                    win::ShellExecuteW(
                        0,
                        ptr::null(),
                        f.as_ptr(),
                        win::wide(&args).as_ptr(),
                        win::wide_path(directory).as_ptr(),
                        1,
                    )
                };
                if result <= 32 {
                    return Err(format!("EXECUTE: Windows {result}."));
                }
                Value::default()
            }
            "SOUND" => {
                let file = win::wide_path(&directory.join(text(0)?));
                win::require(
                    unsafe { win::PlaySoundW(file.as_ptr(), 0, 0x00020002) } != 0,
                    "SOUND",
                )?;
                Value::default()
            }
            "BEEP" => {
                let frequency = int(0)?;
                let ms = if a.len() == 2 { int(1)? } else { 333 };
                if !(37..=32767).contains(&frequency) || !(0..=60000).contains(&ms) {
                    return Err("Недопустимые параметры BEEP.".into());
                }
                win::require(
                    unsafe { win::Beep(frequency as u32, ms as u32) } != 0,
                    "Beep",
                )?;
                Value::default()
            }
            "GETSCREEN" => {
                let h = self.target()?;
                let area = self.area()?;
                if self.frame.as_ref().is_none_or(|f| f.area() != area) {
                    self.frame = Some(Frame::new(area)?);
                }
                self.frame.as_mut().unwrap().capture(h, a)?;
                Value::default()
            }
            _ => {
                return self
                    .frame
                    .as_mut()
                    .ok_or("Сначала выполните GETSCREEN.")?
                    .command(name, a, directory, control);
            }
        };
        Ok(Effect::value(value))
    }
}

struct Clipboard;
impl Clipboard {
    fn open(owner: Handle) -> Result<Self> {
        win::require(unsafe { win::OpenClipboard(owner) } != 0, "OpenClipboard")?;
        Ok(Self)
    }
}
impl Drop for Clipboard {
    fn drop(&mut self) {
        unsafe {
            win::CloseClipboard();
        }
    }
}
fn clipboard_get(owner: Handle) -> Result<String> {
    let _clip = Clipboard::open(owner)?;
    let m = unsafe { win::GetClipboardData(13) };
    if m == 0 {
        return Ok(String::new());
    }
    let len = (unsafe { win::GlobalSize(m) } / 2).min(crate::language::MAX_TEXT);
    let p = unsafe { win::GlobalLock(m) }.cast::<u16>();
    win::require(!p.is_null(), "GlobalLock")?;
    let buf = unsafe { std::slice::from_raw_parts(p, len) };
    let text = String::from_utf16_lossy(&buf[..buf.iter().position(|&c| c == 0).unwrap_or(len)]);
    unsafe {
        win::GlobalUnlock(m);
    }
    Ok(text)
}
fn clipboard_set(owner: Handle, value: &str) -> Result<()> {
    let text = win::wide(value);
    let _clip = Clipboard::open(owner)?;
    let mem = unsafe { win::GlobalAlloc(2, text.len() * 2) };
    win::require(mem != 0, "GlobalAlloc")?;
    let result = (|| {
        let ptr = unsafe { win::GlobalLock(mem) }.cast::<u16>();
        win::require(!ptr.is_null(), "GlobalLock")?;
        unsafe {
            ptr.copy_from_nonoverlapping(text.as_ptr(), text.len());
            win::GlobalUnlock(mem);
        }
        win::require(unsafe { win::EmptyClipboard() } != 0, "EmptyClipboard")?;
        win::require(
            unsafe { win::SetClipboardData(13, mem) } != 0,
            "SetClipboardData",
        )
    })();
    if result.is_err() {
        unsafe {
            win::GlobalFree(mem);
        }
    }
    result
}
