use super::job::diagnostic_location;
use super::*;

impl Editor {
    pub(super) fn start_job(&mut self, check: bool, autorun: bool, step: bool) -> Result<()> {
        if self.job.is_some() || self.recording {
            return Ok(());
        }
        self.sync_flow()?;
        let source = edit_text(self.source, MAX_SOURCE)?;
        if source.len() > MAX_SOURCE {
            return Err(text::SCRIPT_TOO_LARGE.get().into());
        }
        let (target, pid) = self.target;
        let options = self.run_options;
        let remember = self.run_to_remember(check, step);
        let path = match &self.path {
            Some(p) => p.clone(),
            None => std::env::current_dir()
                .map_err(|e| e.to_string())?
                .join("script.cms"),
        };
        self.job = Some(Job::new(
            Request {
                source,
                path,
                arguments: self.arguments.clone(),
                owner: self.hwnd,
                target,
                pid,
                repeats: options.repeats,
                delay: options.delay * 1000,
                interval: options.effective_interval() * 1000,
                check,
                autorun,
                step,
            },
            self.path.is_none(),
        )?);
        if let Some(job) = &mut self.job {
            job.remember = remember;
        }
        crate::messages::set_active(!check);
        self.update_controls();
        self.status_text(if check {
            text::CHECKING
        } else {
            text::STARTING
        });
        unsafe {
            win::SetTimer(self.hwnd, TICK, 35, ptr::null());
        }
        Ok(())
    }
    pub(super) fn finish_recording(&mut self) {
        let text = recorder::finish();
        self.recording = false;
        self.update_controls();
        if !text.is_empty() {
            send(self.source, EM_SETSEL, usize::MAX, 0);
            let end = unsafe { win::GetWindowTextLengthW(self.source) } as usize;
            send(self.source, EM_SETSEL, end, end as isize);
            send(
                self.source,
                EM_REPLACESEL,
                1,
                win::wide(&format!("\r\n{text}")).as_ptr() as isize,
            );
            self.dirty = true;
            self.caption();
            self.view.refresh();
        }
        self.status_text(text::RECORDING_FINISHED);
        unsafe {
            win::KillTimer(self.hwnd, TICK);
        }
    }
    pub(super) fn tick(&mut self) {
        if self.recording && recorder::full() {
            self.finish_recording();
            self.status_text(text::RECORDING_LIMIT);
        }
        let Some(mut job) = self.job.take() else {
            return;
        };
        let mut ready = false;
        if job.stdin.is_none() {
            match job.request.try_recv() {
                Ok(Ok(w)) => {
                    job.stdin = Some(w);
                    job.sync_locale();
                    ready = true;
                }
                Ok(Err(e)) => {
                    self.status(&e.to_string());
                    job.error = true;
                }
                _ => {}
            }
        }
        if job.deadline.is_some() {
            job.send_stop();
        }
        if job.deadline.is_some_and(|d| d <= Instant::now()) {
            let _ = job.child.kill();
            job.deadline = None;
            self.status_text(text::WORKER_TERMINATED);
            job.error = true;
        }
        let mut changed = false;
        let mut show_code = false;
        let mut pause_changed = false;
        let omitted = job.overflow.swap(0, std::sync::atomic::Ordering::Relaxed);
        if omitted > 0 {
            self.append_log(text::LOG_OVERFLOW.with(omitted));
            changed = true;
        }
        let mut disconnected = false;
        for _ in 0..768 {
            let line = match job.output.try_recv() {
                Ok(line) => line,
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    disconnected = true;
                    break;
                }
            };
            if let Some((kind, value)) = line.split_once('\t') {
                match kind {
                    "log" => {
                        self.append_log(value.replace('\u{2028}', "\r\n"));
                        changed = true;
                    }
                    "clear" => {
                        self.lines.clear();
                        changed = true;
                    }
                    "error" => {
                        self.status(value);
                        let error = diagnostic_location(value).map(|(path, line)| {
                            let root = path == job.path;
                            ErrorLocation {
                                path: (!(root && job.untitled)).then(|| path.to_owned()),
                                document: root.then_some(self.document),
                                line,
                            }
                        });
                        self.push_log(LogLine {
                            text: value.into(),
                            error,
                        });
                        changed = true;
                        job.error = true;
                    }
                    "title" => {
                        self.title = value.into();
                        self.caption();
                    }
                    "show" => {
                        self.show_log = value == "1";
                        self.layout();
                    }
                    "state" => {
                        if value == "running"
                            && let Some(run) = job.remember.take()
                        {
                            changed |= self.remember_run(&run);
                        }
                        let message = match value {
                            "opened" => text::SCRIPT_OPENED,
                            "running" if job.deadline.is_some() || job.paused => continue,
                            "running" => text::RUNNING,
                            "stopped" => text::STOPPED,
                            "completed" => text::RUN_COMPLETED,
                            _ => continue,
                        };
                        self.status_text(message);
                    }
                    "variables" if job.paused && job.deadline.is_none() => {
                        job.variables = value.replace('\u{2028}', "\r\n");
                    }
                    "variables" => {}
                    "paused" if job.paused && job.deadline.is_none() => {
                        job.pause_confirmed = true;
                        pause_changed = true;
                        if let Some((line, path)) = value.split_once('\t')
                            && let Ok(line) = line.parse::<usize>()
                        {
                            if Path::new(path) == job.path {
                                show_code = self.flow.active && self.tabs.panel() == 0;
                                self.view.mark_paused_line(Some(line));
                            }
                            self.status_value(text::PAUSED_AT, format_args!("{path}({line})"));
                        } else {
                            self.status_text(text::PAUSED);
                        }
                    }
                    "paused" => {}
                    "checked" => {
                        self.status_value(text::SYNTAX_CHECKED, value);
                        self.append_log(text::SYNTAX_CHECKED.with(value));
                        changed = true;
                    }
                    "hint" => {
                        self.status(&value.replace('\u{2028}', "  "));
                        unsafe {
                            MessageBeep(0);
                        }
                    }
                    "close" => {
                        self.close_after_stop = true;
                    }
                    "steps" => {}
                    _ => self.status(value),
                }
            }
        }
        if changed {
            self.refresh_log();
        }
        if disconnected && let Ok(Some(exit)) = job.child.try_wait() {
            self.view.mark_paused_line(None);
            crate::messages::set_active(false);
            if !exit.success() && !job.error {
                self.status_value(text::WORKER_EXIT, exit);
            }
            unsafe {
                win::KillTimer(self.hwnd, TICK);
            }
            self.update_controls();
            if std::mem::take(&mut self.close_after_stop) {
                unsafe {
                    win::PostMessageW(self.hwnd, FINISH_EXIT, 0, 0);
                }
            }
            return;
        }
        self.job = Some(job);
        if show_code {
            self.show_flow(false);
        }
        if ready || pause_changed {
            self.update_controls();
        }
    }
}
