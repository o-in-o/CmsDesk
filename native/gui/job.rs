use super::*;

pub(super) struct Job {
    pub(super) child: Child,
    pub(super) stdin: Option<ChildStdin>,
    pub(super) request: Receiver<std::io::Result<ChildStdin>>,
    pub(super) output: Receiver<String>,
    pub(super) overflow: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    pub(super) paused: bool,
    pub(super) pause_confirmed: bool,
    pub(super) variables: String,
    pub(super) deadline: Option<Instant>,
    pub(super) stop_sent: bool,
    pub(super) locale: Locale,
    pub(super) error: bool,
    pub(super) path: PathBuf,
    pub(super) untitled: bool,
    pub(super) remember: Option<crate::startup::LastRun>,
}
impl Job {
    pub(super) fn new(request: Request, untitled: bool) -> Result<Self> {
        let path = request.path.clone();
        let paused = request.step;
        let locale = localization::current();
        let mut child = Command::new(std::env::current_exe().map_err(|e| e.to_string())?)
            .arg("--worker")
            .arg(locale.code())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .creation_flags(0x08000000)
            .spawn()
            .map_err(|e| e.to_string())?;
        unsafe {
            AllowSetForegroundWindow(child.id());
        }
        let mut input = child.stdin.take().unwrap();
        let out = child.stdout.take().unwrap();
        let (ready, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            let result = request.send(&mut input).map(|_| input);
            let _ = ready.send(result);
        });
        let (tx, rx) = mpsc::sync_channel(512);
        let overflow = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let dropped = overflow.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(out).lines() {
                let Ok(line) = line else {
                    break;
                };
                if line.starts_with("log\t") || line.starts_with("hint\t") {
                    match tx.try_send(line) {
                        Ok(()) => {}
                        Err(mpsc::TrySendError::Full(_)) => {
                            dropped.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        }
                        Err(mpsc::TrySendError::Disconnected(_)) => break,
                    }
                } else if tx.send(line).is_err() {
                    break;
                }
            }
        });
        Ok(Self {
            child,
            stdin: None,
            request: receiver,
            output: rx,
            overflow,
            paused,
            pause_confirmed: false,
            variables: String::new(),
            deadline: None,
            stop_sent: false,
            locale,
            error: false,
            path,
            untitled,
            remember: None,
        })
    }
    pub(super) fn command(&mut self, line: &[u8]) {
        if let Some(w) = &mut self.stdin {
            let _ = w.write_all(line);
        }
    }
    pub(super) fn sync_locale(&mut self) {
        let locale = localization::current();
        if self.locale != locale && self.stdin.is_some() {
            self.command(format!("locale {}\n", locale.code()).as_bytes());
            self.locale = locale;
        }
    }
    pub(super) fn stop(&mut self) {
        if self.deadline.is_none() {
            self.deadline = Some(Instant::now() + Duration::from_millis(1500));
        }
        self.send_stop();
    }
    pub(super) fn send_stop(&mut self) {
        if self.stdin.is_some() && !self.stop_sent {
            self.command(b"stop\n");
            self.stop_sent = true;
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct RunOptions {
    pub(super) repeats: u32,
    pub(super) delay: u32,
    pub(super) interval: u32,
}

impl Default for RunOptions {
    fn default() -> Self {
        Self {
            repeats: 1,
            delay: 0,
            interval: 0,
        }
    }
}

impl RunOptions {
    pub(super) fn repeats(self) -> bool {
        self.repeats != 1
    }

    pub(super) fn effective_interval(self) -> u32 {
        if self.repeats() { self.interval } else { 0 }
    }

    pub(super) fn is_custom(self) -> bool {
        self.repeats() || self.delay != 0
    }
}

pub(super) const SET_RUN_COUNT: usize = 1;
pub(super) const TOGGLE_UNTIL_STOPPED: usize = 2;
pub(super) const SET_RUN_DELAY: usize = 3;
pub(super) const SET_RUN_INTERVAL: usize = 4;

pub(super) struct LogLine {
    pub(super) text: String,
    pub(super) error: Option<ErrorLocation>,
}

#[derive(Clone)]
pub(super) struct ErrorLocation {
    pub(super) path: Option<PathBuf>,
    pub(super) document: Option<u64>,
    pub(super) line: usize,
}

pub(super) fn diagnostic_location(message: &str) -> Option<(&Path, usize)> {
    let (location, _) = message.split_once("): ")?;
    let (path, line) = location.rsplit_once('(')?;
    let path = Path::new(path);
    let line = line.parse().ok()?;
    (path.is_absolute() && line > 0).then_some((path, line))
}
