use crate::{
    language::{self, Result, Value},
    vm::{Argument, Control, Effect, Host, RunOptions, Vm},
};
use std::path::Path;
#[derive(Default)]
pub(super) struct Model {
    pub(super) log: Vec<String>,
    pub(super) position: (i32, i32),
    pub(super) finds: usize,
    pub(super) actions: Vec<String>,
    pub(super) mouse_read: Option<std::sync::mpsc::Sender<()>>,
    pub(super) debug: Option<std::sync::mpsc::Sender<String>>,
}
impl Host for Model {
    fn system(&mut self, n: &str) -> Result<Value> {
        match n {
            "$_XMOUSE" => {
                if let Some(read) = self.mouse_read.take() {
                    let _ = read.send(());
                }
                Ok(Value::Number(f64::from(self.position.0)))
            }
            "$_YMOUSE" => Ok(Value::Number(f64::from(self.position.1))),
            "$_HWND_SELF" => Ok(Value::Number(1.0)),
            _ => Err(n.into()),
        }
    }
    fn notice(&mut self, kind: &str, text: &str) {
        if kind == "log" {
            self.log.push(text.into());
        }
        if matches!(kind, "variables" | "paused")
            && let Some(debug) = &self.debug
        {
            let _ = debug.send(text.into());
        }
    }
    fn call(&mut self, n: &str, args: &[Argument], _: &Path, control: &Control) -> Result<Effect> {
        self.actions.push(n.into());
        let integer = |i: usize| args[i].value()?.integer();
        match n {
            "WNDFIND" => {
                self.finds += 1;
                if self.finds == 2 {
                    control.set(2);
                    return Ok(Effect::default());
                }
                return Ok(Effect::value(Value::Number(321.0)));
            }
            "WNDGETINFO" => {
                let outputs = [100.0, 100.0, 800.0, 600.0]
                    .into_iter()
                    .enumerate()
                    .map(|(i, v)| Ok((args[i + 1].slot()?, Value::Number(v))))
                    .collect::<Result<_>>()?;
                return Ok(Effect {
                    outputs,
                    ..Effect::default()
                });
            }
            "MOVE" => self.position = (integer(0)?, integer(1)?),
            "HSET" => (),
            "HGET" => return Ok(Effect::value(Value::Number(321.0))),
            "HGETPID" => return Ok(Effect::value(Value::Number(777.0))),
            "MOVER" => {
                self.position.0 += integer(0)?;
                self.position.1 += integer(1)?;
            }
            "WNDSTATE" | "WNDBUMP" => (),
            _ => return Err(n.into()),
        }
        Ok(Effect::default())
    }
}
pub(super) fn run(text: &str) -> Result<Vec<String>> {
    let s = language::compile(text, Path::new("test.cms"))?;
    let c = Control::default();
    let mut m = Vm::new(&s, Model::default(), std::env::temp_dir(), &c);
    m.run(RunOptions {
        repeats: 1,
        max_steps: 1_000_000,
        ..RunOptions::default()
    })?;
    Ok(m.host.log)
}
pub(super) struct Scratch(pub(super) std::path::PathBuf);
impl Scratch {
    pub(super) fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("cmsdesk-{}-{name}", std::process::id()));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
