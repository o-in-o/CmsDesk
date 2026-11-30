use crate::localization::{self, Locale, text};
use crate::{
    desktop::Desktop,
    language::{self, MAX_SOURCE, Result},
    vm::{Control, Host, RunOptions, Vm},
    win::Handle,
};
use std::{
    io::{self, BufRead, BufReader, Read, Write},
    path::PathBuf,
    sync::Arc,
    thread,
};

pub struct Request {
    pub source: String,
    pub path: PathBuf,
    pub arguments: String,
    pub owner: Handle,
    pub target: Handle,
    pub pid: u32,
    pub repeats: u32,
    pub delay: u32,
    pub interval: u32,
    pub check: bool,
    pub autorun: bool,
    pub step: bool,
}
impl Request {
    pub fn send(&self, mut w: impl Write) -> io::Result<()> {
        let path = self.path.to_string_lossy();
        writeln!(
            w,
            "CMS2 {} {} {} {} {} {} {} {} {} {}",
            self.source.len(),
            path.len(),
            self.arguments.len(),
            self.owner,
            self.target,
            self.pid,
            self.repeats,
            self.delay,
            self.interval,
            u8::from(self.check) | u8::from(self.autorun) << 1 | u8::from(self.step) << 2
        )?;
        w.write_all(path.as_bytes())?;
        w.write_all(self.arguments.as_bytes())?;
        w.write_all(self.source.as_bytes())?;
        w.flush()
    }
    fn load(r: &mut impl BufRead) -> Result<Self> {
        let e = |e: io::Error| e.to_string();
        let mut header = String::new();
        r.take(1024).read_line(&mut header).map_err(e)?;
        let parts = header.split_ascii_whitespace().collect::<Vec<_>>();
        if parts.len() != 11 || parts[0] != "CMS2" || !header.ends_with('\n') {
            return Err(text::INVALID_WORKER_REQUEST.get().into());
        }
        let parse = |i: usize| {
            parts[i]
                .parse::<u32>()
                .map_err(|_| text::INVALID_REQUEST_NUMBER.get().to_owned())
        };
        let mut read_string = |i: usize, max: usize| -> Result<String> {
            let len = parse(i)? as usize;
            if len > max {
                return Err(text::REQUEST_TOO_LARGE.get().into());
            }
            let mut b = vec![0; len];
            r.read_exact(&mut b).map_err(e)?;
            String::from_utf8(b).map_err(|_| text::EXPECTED_UTF8.get().into())
        };
        let path = PathBuf::from(read_string(2, 131072)?);
        let arguments = read_string(3, 131072)?;
        let source = read_string(1, MAX_SOURCE)?;
        let options = parse(10)?;
        let handle = |i: usize| {
            parts[i]
                .parse()
                .map_err(|_| text::INVALID_HWND.get().to_owned())
        };
        Ok(Self {
            source,
            path,
            arguments,
            owner: handle(4)?,
            target: handle(5)?,
            pid: parse(6)?,
            repeats: parse(7)?,
            delay: parse(8)?,
            interval: parse(9)?,
            check: options & 1 != 0,
            autorun: options & 2 != 0,
            step: options & 4 != 0,
        })
    }
}
pub fn notice(mut out: impl Write, kind: &str, text: &str) -> io::Result<()> {
    let max = if kind == "log" { 2048 } else { 8192 };
    let end = text.floor_char_boundary(text.len().min(max));
    writeln!(
        out,
        "{kind}\t{}",
        text[..end].replace('\r', "").replace('\n', "\u{2028}")
    )?;
    out.flush()
}
pub fn worker() -> Result<()> {
    let mut input = BufReader::new(io::stdin());
    let request = Request::load(&mut input)?;
    let control = Arc::new(Control::default());
    if request.step {
        control.set(1);
        control.step();
    }
    let remote = control.clone();
    thread::spawn(move || {
        let mut command = String::new();
        loop {
            command.clear();
            match input.by_ref().take(64).read_line(&mut command) {
                Ok(0) | Err(_) => {
                    remote.set(2);
                    thread::sleep(std::time::Duration::from_millis(2000));
                    std::process::exit(0);
                }
                Ok(_) => match command.trim_end() {
                    "pause" => remote.set(1),
                    "resume" => remote.set(0),
                    "step" => remote.step(),
                    "stop" => {
                        remote.set(2);
                        break;
                    }
                    command => {
                        if let Some(code) = command.strip_prefix("locale ")
                            && let Some(locale) =
                                Locale::ALL.into_iter().find(|locale| locale.code() == code)
                        {
                            localization::set_current(locale);
                        }
                    }
                },
            }
        }
    });
    let script = language::compile(&request.source, &request.path)?;
    if !script.title.is_empty() {
        notice(io::stdout(), "title", &script.title).map_err(|e| e.to_string())?;
    }
    if request.autorun && !script.autorun {
        notice(io::stdout(), "state", "opened").map_err(|e| e.to_string())?;
        return Ok(());
    }
    if request.check {
        notice(io::stdout(), "checked", &script.code.len().to_string())
            .map_err(|e| e.to_string())?;
        return Ok(());
    }
    let mut desktop = Desktop::new(request.owner, Box::new(io::stdout()));
    if request.target != 0 {
        desktop.bind(request.target, request.pid)?;
    }
    let dir = request
        .path
        .parent()
        .unwrap_or(std::path::Path::new("."))
        .to_owned();
    let mut vm = Vm::new(&script, desktop, dir, &control);
    vm.arguments = request.arguments;
    vm.host.notice("state", "running");
    let result = vm.run(RunOptions {
        repeats: request.repeats,
        delay: request.delay,
        interval: request.interval,
        max_steps: 0,
    })?;
    vm.host.notice(
        if result.close { "close" } else { "state" },
        if result.stopped {
            "stopped"
        } else {
            "completed"
        },
    );
    vm.host.notice("steps", &result.steps.to_string());
    Ok(())
}
