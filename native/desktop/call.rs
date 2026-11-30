use super::clipboard::{clipboard_get, clipboard_set};
use super::find::find_window;
use super::*;

impl Host for Desktop {
    fn system(&mut self, name: &str) -> Result<Value> {
        Desktop::system(self, name)
    }

    fn notice(&mut self, kind: &str, message: &str) {
        Desktop::notice(self, kind, message);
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
                return Err(text::NEGATIVE_DELAY.get().into());
            }
            if !control.wait(Duration::from_millis(ms as u64)) {
                return Err(text::STOPPED.get().into());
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
                    return Err(text::BOUND_MOVER.get().into());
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
                    .ok_or(text::WHEEL_RANGE.get())?;
                let target = self.target()?;
                if target == 0 {
                    Self::mouse(0x800, 0, 0, delta as u32)?;
                } else {
                    let mut p = self.position;
                    win::require(
                        unsafe { win::ClientToScreen(target, &mut p) } != 0,
                        "ClientToScreen",
                    )?;
                    let d = i16::try_from(delta).map_err(|_| text::WHEEL_RANGE.get())?;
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
                    return Err(text::NEGATIVE_DELAY.get().into());
                }
                for code in text.encode_utf16() {
                    if control.stopped() {
                        return Err(text::STOPPED.get().into());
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
                    return Err(text::FOREGROUND_DENIED.get().into());
                }
                Value::default()
            }
            "WNDSTATE" => {
                let w = h()?;
                let state = int(1)?;
                if !(0..=1).contains(&state) {
                    return Err(text::WINDOW_STATE.get().into());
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
            "HGETTEXT" => Value::text(win::control_text(h()?)?)?,
            "HSETTEXT" => {
                win::set_control_text(h()?, &text(1)?)?;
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
                Value::text(dialogs::script_input(
                    &text(0)?,
                    &text(1)?,
                    timeout,
                    control,
                )?)?
            }
            "RADIOBOX" => {
                let choices = (1..a.len()).map(text).collect::<Result<Vec<_>>>()?;
                number(dialogs::script_choice(&text(0)?, &choices, control)?)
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
                    return Err(text::BEEP_PARAMETERS.get().into());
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
                    .ok_or(text::GETSCREEN_FIRST.get())?
                    .command(name, a, directory, control);
            }
        };
        Ok(Effect::value(value))
    }
}
