use crate::language::{MAX_ARRAY, Op, Result, Script, Slot, Value, finite};
use std::{
    collections::HashMap,
    io::Write,
    path::{Path, PathBuf},
    sync::{
        Condvar, Mutex,
        atomic::{AtomicU8, Ordering},
    },
    time::{Duration, Instant},
};

#[derive(Debug)]
pub enum Argument {
    Value(Value),
    Reference(Slot),
}
impl Argument {
    pub fn value(&self) -> Result<&Value> {
        if let Self::Value(v) = self {
            Ok(v)
        } else {
            Err("Ожидалось значение.".into())
        }
    }
    pub fn slot(&self) -> Result<Slot> {
        if let Self::Reference(s) = self {
            Ok(*s)
        } else {
            Err("Ожидалась переменная.".into())
        }
    }
}
#[derive(Default)]
pub struct Effect {
    pub value: Value,
    pub outputs: Vec<(Slot, Value)>,
    pub array: Option<(Slot, Vec<Value>)>,
    pub matched: Option<(i32, i32)>,
}
impl Effect {
    pub fn value(value: Value) -> Self {
        Self {
            value,
            ..Self::default()
        }
    }
}
pub trait Host {
    fn system(&mut self, name: &str) -> Result<Value>;
    fn call(
        &mut self,
        name: &str,
        args: &[Argument],
        directory: &Path,
        control: &Control,
    ) -> Result<Effect>;
    fn notice(&mut self, kind: &str, text: &str);
}

#[derive(Default)]
pub struct Control {
    state: AtomicU8,
    lock: Mutex<()>,
    changed: Condvar,
}
impl Control {
    pub fn set(&self, state: u8) {
        let _guard = self.lock.lock().unwrap();
        if !self.stopped() {
            self.state.store(state, Ordering::Release);
        }
        self.changed.notify_all();
    }
    pub fn stopped(&self) -> bool {
        self.state.load(Ordering::Acquire) == 2
    }
    pub fn wait(&self, sleep: Duration) -> bool {
        self.wait_until(Instant::now() + sleep)
    }
    fn wait_until(&self, mut until: Instant) -> bool {
        if self.state.load(Ordering::Acquire) == 0 && Instant::now() >= until {
            return true;
        }
        let mut guard = self.lock.lock().unwrap();
        loop {
            match self.state.load(Ordering::Acquire) {
                2 => return false,
                1 => {
                    let at = Instant::now();
                    guard = self
                        .changed
                        .wait_while(guard, |_| self.state.load(Ordering::Acquire) == 1)
                        .unwrap();
                    until += at.elapsed();
                }
                _ => {
                    let Some(delay) = until.checked_duration_since(Instant::now()) else {
                        return true;
                    };
                    guard = self.changed.wait_timeout(guard, delay).unwrap().0;
                }
            }
        }
    }
}

struct Frame {
    pc: usize,
    locals: Vec<(Slot, Value)>,
    switches: HashMap<usize, Value>,
}
struct Fiber {
    pc: usize,
    active: bool,
    wake: Instant,
    frames: Vec<Frame>,
    switches: HashMap<usize, Value>,
}
impl Fiber {
    fn new(pc: usize, active: bool) -> Self {
        Self {
            pc,
            active,
            wake: Instant::now(),
            frames: vec![],
            switches: HashMap::new(),
        }
    }
}
#[derive(Default)]
pub struct RunOptions {
    pub repeats: u32,
    pub delay: u32,
    pub interval: u32,
    pub max_steps: u64,
}
pub struct RunResult {
    pub steps: u64,
    pub stopped: bool,
    pub close: bool,
}

pub struct Vm<'a, H> {
    pub script: &'a Script,
    pub host: H,
    pub directory: PathBuf,
    pub control: &'a Control,
    pub halted: bool,
    pub close: bool,
    pub arguments: String,
    globals: Vec<Option<Value>>,
    arrays: HashMap<Slot, Vec<Value>>,
    fibers: Vec<Fiber>,
    current: usize,
    returns: [Value; 2],
    random: u64,
    dynamic: HashMap<String, Value>,
}
impl<'a, H: Host> Vm<'a, H> {
    pub fn new(script: &'a Script, host: H, directory: PathBuf, control: &'a Control) -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;
        Self {
            script,
            host,
            directory,
            control,
            halted: false,
            close: false,
            arguments: String::new(),
            globals: vec![None; script.slots.len()],
            arrays: HashMap::new(),
            returns: Default::default(),
            fibers: std::iter::once(Fiber::new(0, true))
                .chain(script.threads.iter().map(|t| Fiber::new(t.start, t.active)))
                .collect(),
            current: 0,
            random: seed | 1,
            dynamic: HashMap::new(),
        }
    }
    fn local(&self, s: Slot) -> Option<&Value> {
        self.fibers[self.current]
            .frames
            .last()?
            .locals
            .iter()
            .find(|l| l.0 == s)
            .map(|l| &l.1)
    }
    pub fn get(&mut self, slot: Slot) -> Result<Value> {
        let name = self.script.slots[slot].as_str();
        if name.starts_with("$_") {
            return match name {
                "$_LINE" => {
                    let next = self.fibers[self.current].pc;
                    let line = next
                        .checked_sub(1)
                        .and_then(|pc| self.script.code.get(pc))
                        .map_or(0, |instruction| instruction.line);
                    Ok(Value::Number(line as f64))
                }
                "$_RETURN1" => Ok(self.returns[0].clone()),
                "$_RETURN2" => Ok(self.returns[1].clone()),
                "$_PDIR" => Value::text(format!("{}\\", self.directory.display())),
                "$_PARAM_STR" => Value::text(self.arguments.clone()),
                "$_ARCH_SYS" => Ok(Value::Number(64.0)),
                "$_VER_SELF" => Value::text(env!("CARGO_PKG_VERSION").into()),
                _ => self.host.system(name),
            };
        }
        Ok(self
            .local(slot)
            .or(self.globals[slot].as_ref())
            .cloned()
            .unwrap_or_default())
    }
    pub fn defined(&self, s: Slot) -> bool {
        self.local(s).is_some() || self.globals[s].is_some()
    }
    pub fn assign(&mut self, s: Slot, v: Value) {
        match self.script.slots[s].as_str() {
            "$_RETURN1" => {
                self.returns[0] = v;
                return;
            }
            "$_RETURN2" => {
                self.returns[1] = v;
                return;
            }
            _ => {}
        }
        if let Some(l) = self.fibers[self.current]
            .frames
            .last_mut()
            .and_then(|f| f.locals.iter_mut().find(|l| l.0 == s))
        {
            l.1 = v;
        } else {
            self.globals[s] = Some(v);
        }
    }
    pub fn remove(&mut self, s: Slot) {
        self.globals[s] = None;
        self.arrays.remove(&s);
    }
    pub fn dynamic(&mut self, name: &str, set: Option<Value>) -> Result<Value> {
        let key = format!("${}", name.trim_start_matches('$').to_ascii_uppercase());
        if let Some(&slot) = self.script.index.get(&key) {
            if let Some(v) = set {
                self.assign(slot, v);
                return Ok(Value::default());
            }
            return self.get(slot);
        }
        if let Some(v) = set {
            if self.dynamic.len() >= 100_000 && !self.dynamic.contains_key(&key) {
                return Err("Слишком много переменных.".into());
            }
            self.dynamic.insert(key, v);
            return Ok(Value::default());
        }
        Ok(self.dynamic.get(&key).cloned().unwrap_or_default())
    }
    pub fn array_get(&self, s: Slot, i: usize) -> Value {
        self.array(s).get(i).cloned().unwrap_or_default()
    }
    pub fn array(&self, s: Slot) -> &[Value] {
        self.arrays.get(&s).map_or(&[], Vec::as_slice)
    }
    pub fn array_mut(&mut self, s: Slot) -> &mut Vec<Value> {
        self.arrays.entry(s).or_default()
    }
    pub fn set_element(&mut self, s: Slot, i: i32, v: Value) -> Result<()> {
        if i < 0 || i as usize >= MAX_ARRAY {
            return Err("Индекс массива вне диапазона.".into());
        }
        let a = self.array_mut(s);
        let i = i as usize;
        if i >= a.len() {
            a.resize_with(i + 1, Value::default);
        }
        a[i] = v;
        Ok(())
    }
    pub fn random(&mut self, span: u64) -> u64 {
        let mut x = self.random;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.random = x;
        ((u128::from(x) * u128::from(span)) >> 64) as u64
    }
    pub fn delay(&mut self, ms: f64) -> Result<()> {
        if !ms.is_finite() || !(0.0..=365.0 * 86_400_000.0).contains(&ms) {
            return Err("Задержка вне диапазона.".into());
        }
        self.fibers[self.current].wake = Instant::now() + Duration::from_millis(ms.ceil() as u64);
        Ok(())
    }
    pub fn write(&mut self, line: &str) -> Result<()> {
        self.host.notice("log", line);
        if let Some(file) = &self.script.logfile {
            std::fs::OpenOptions::new()
                .append(true)
                .create(true)
                .open(self.directory.join(file))
                .and_then(|mut f| writeln!(f, "{line}"))
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }
    pub fn other(&mut self, name: &str, args: &[Argument]) -> Result<Value> {
        let result = self.host.call(name, args, &self.directory, self.control)?;
        for (s, v) in result.outputs {
            self.assign(s, v);
        }
        if let Some((s, a)) = result.array {
            *self.array_mut(s) = a;
        }
        if let Some((x, y)) = result.matched {
            self.returns = [Value::Number(x as f64), Value::Number(y as f64)];
        }
        Ok(result.value)
    }
    fn execute(&mut self, op: &Op) -> Result<()> {
        let i = self.current;
        match op {
            Op::Assign(slot, index, value) => {
                if let Some(index) = index {
                    let index = index.eval(self)?.integer()?;
                    let v = value.eval(self)?;
                    self.set_element(*slot, index, v)?;
                } else {
                    let v = value.eval(self)?;
                    self.assign(*slot, v);
                }
            }
            Op::Branch(expr, target) => {
                if !expr.eval(self)?.truth()? {
                    self.fibers[i].pc = *target;
                }
            }
            Op::Jump(target) => self.fibers[i].pc = *target,
            Op::Inc(slot, expr) => {
                let n = self.get(*slot)?.number()? + expr.eval(self)?.number()?;
                self.assign(*slot, Value::Number(finite(n)?));
            }
            Op::Call(cmd, args) => {
                crate::commands::invoke(cmd, args, self)?;
            }
            Op::Sub(index, args) => {
                if self.fibers[i].frames.len() >= 128 {
                    return Err("Глубина вызовов подпрограмм превышает 128.".into());
                }
                let sub = &self.script.subs[*index];
                let mut locals = Vec::with_capacity(args.len());
                for (slot, arg) in sub.params.iter().zip(args) {
                    locals.push((*slot, arg.eval(self)?));
                }
                let f = &mut self.fibers[i];
                let switches = std::mem::take(&mut f.switches);
                f.frames.push(Frame {
                    pc: f.pc,
                    locals,
                    switches,
                });
                f.pc = sub.start;
            }
            Op::Return => {
                let f = &mut self.fibers[i];
                let frame = f.frames.pop().ok_or("END_SUB без вызова.")?;
                f.pc = frame.pc;
                f.switches = frame.switches;
            }
            Op::Thread(id, state) => {
                let state = state.eval(self)?.integer()?;
                if !(0..=2).contains(&state) {
                    return Err("Состояние потока должно быть 0, 1 или 2.".into());
                }
                if state == 2 {
                    self.fibers[*id + 1] = Fiber::new(self.script.threads[*id].start, false);
                } else {
                    self.fibers[*id + 1].active = state == 1;
                }
            }
            Op::Select(id, value) => {
                let v = value.eval(self)?;
                self.fibers[i].switches.insert(*id, v);
            }
            Op::Case(id, expr, target) => {
                let value = expr.eval(self)?;
                if self.fibers[i]
                    .switches
                    .get(id)
                    .is_none_or(|v| !v.compare(&value).is_eq())
                {
                    self.fibers[i].pc = *target;
                }
            }
        }
        Ok(())
    }
    pub fn run(&mut self, options: RunOptions) -> Result<RunResult> {
        let mut progress = RunResult {
            steps: 0,
            stopped: false,
            close: false,
        };
        if self.script.code.is_empty() {
            return Ok(progress);
        }
        if !self
            .control
            .wait(Duration::from_millis(u64::from(options.delay)))
        {
            progress.stopped = true;
            return Ok(progress);
        }
        let mut passes = 0u64;
        let mut ready = Instant::now();
        'run: while !self.halted {
            if !self.control.wait_until(ready) {
                progress.stopped = true;
                break;
            }
            for i in 0..self.fibers.len() {
                self.current = i;
                for _ in 0..256 {
                    let fiber = &mut self.fibers[i];
                    if !fiber.active || fiber.wake > ready {
                        break;
                    }
                    if self.halted {
                        break 'run;
                    }
                    if self.control.stopped() {
                        progress.stopped = true;
                        break 'run;
                    }
                    let pc = fiber.pc;
                    let Some(ins) = self.script.code.get(pc) else {
                        if i != 0 || pc != self.script.code.len() {
                            return Err("Выход за границы сценария.".into());
                        }
                        passes += 1;
                        if options.repeats != 0 && passes >= u64::from(options.repeats) {
                            break 'run;
                        }
                        fiber.pc = 0;
                        if options.interval > 0 {
                            fiber.wake =
                                Instant::now() + Duration::from_millis(u64::from(options.interval));
                            break;
                        }
                        continue;
                    };
                    fiber.pc += 1;
                    progress.steps += 1;
                    if options.max_steps > 0 && progress.steps > options.max_steps {
                        return Err("Достигнут предел инструкций.".into());
                    }
                    if let Err(e) = self.execute(&ins.op) {
                        if self.control.stopped() {
                            progress.stopped = true;
                            break 'run;
                        }
                        return Err(format!(
                            "{}({}): {e}",
                            self.script.files[ins.file].display(),
                            ins.line
                        ));
                    }
                }
            }
            ready = Instant::now();
            if let Some(next) = self
                .fibers
                .iter()
                .filter(|f| f.active)
                .map(|f| f.wake)
                .min()
                && next > ready
            {
                if !self.control.wait_until(next) {
                    progress.stopped = true;
                    break;
                }
                ready = Instant::now();
            }
        }
        progress.close = self.close;
        Ok(progress)
    }
}
