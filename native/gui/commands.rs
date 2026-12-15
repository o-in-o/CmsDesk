use super::*;

impl Editor {
    pub(super) fn controls(&mut self, id: u16) -> Result<()> {
        if let Some(entry) = crate::catalog::entry(id) {
            return self.insert_command(entry);
        }
        if self.flow.active {
            match id {
                SEARCH | FIND_NEXT | COORDS | TEMPLATES | RECORD => return Ok(()),
                _ => {}
            }
        }
        match id {
            FLOW if self.job.is_none() && !self.recording => self.toggle_flow()?,
            UNDO if self.job.is_none() && !self.recording => self.undo()?,
            NEW => {
                if self.allow_replace()? {
                    self.set_source(None, "");
                }
            }
            OPEN => {
                if self.allow_replace()?
                    && let Some(path) = file_dialog(self.hwnd, false, None)?
                {
                    self.load(path)?;
                }
            }
            FIRST_RECENT..=LAST_RECENT => {
                if let Some(path) = self
                    .recent
                    .paths()
                    .get(usize::from(id - FIRST_RECENT))
                    .cloned()
                    && self.allow_replace()?
                {
                    self.load(path)?;
                }
            }
            SAVE | SAVE_AS => {
                self.save(id == SAVE_AS)?;
            }
            EXIT => unsafe {
                win::PostMessageW(self.hwnd, WM_CLOSE, 0, 0);
            },
            RUN | CHECK => self.start_job(id == CHECK, false, false)?,
            STEP => {
                if let Some(job) = &mut self.job {
                    if job.pause_confirmed && job.deadline.is_none() {
                        job.pause_confirmed = false;
                        job.command(b"step\n");
                        self.view.mark_paused_line(None);
                        self.status_text(text::STEPPING);
                        self.update_controls();
                    }
                } else {
                    self.start_job(false, false, true)?;
                }
            }
            VARIABLES => unsafe {
                win::PostMessageW(self.hwnd, SHOW_VARIABLES, 0, 0);
            },
            ABOUT => unsafe {
                win::PostMessageW(self.hwnd, SHOW_ABOUT, 0, 0);
            },
            RUN_OPTIONS => self.show_run_options()?,
            STOP => {
                if self.recording {
                    self.finish_recording();
                }
                if let Some(job) = &mut self.job {
                    job.stop();
                    self.view.mark_paused_line(None);
                    self.status_text(text::STOPPING);
                    self.update_controls();
                }
            }
            PAUSE => {
                if let Some(job) = &mut self.job
                    && job.stdin.is_some()
                    && job.deadline.is_none()
                {
                    job.paused = !job.paused;
                    job.pause_confirmed = false;
                    job.command(if job.paused { b"pause\n" } else { b"resume\n" });
                    let paused = job.paused;
                    self.update_controls();
                    if !paused {
                        self.view.mark_paused_line(None);
                        self.status_text(text::RUNNING);
                    }
                }
            }
            RECORD => {
                if self.job.is_some() {
                    return Ok(());
                }
                if self.recording {
                    self.finish_recording();
                } else {
                    recorder::start(self.record_move, self.record_relative)?;
                    self.recording = true;
                    self.update_controls();
                    self.status_text(text::RECORDING);
                    unsafe {
                        win::SetTimer(self.hwnd, TICK, 120, ptr::null());
                    }
                }
            }
            INTERFACE_LANGUAGE => self.choose_language()?,
            START_WITH_WINDOWS | RUN_LAST_AT_STARTUP => self.toggle_startup(id)?,
            MODULES => self.show_modules()?,
            RECORD_MOVE | RECORD_RELATIVE => {
                let flag = if id == RECORD_MOVE {
                    &mut self.record_move
                } else {
                    &mut self.record_relative
                };
                *flag = !*flag;
                let checked = *flag;
                unsafe {
                    CheckMenuItem(
                        GetMenu(self.hwnd),
                        u32::from(id),
                        if checked { 8 } else { 0 },
                    );
                }
            }
            MINIMIZE_TO_TRAY => {
                self.tray.toggle()?;
                unsafe {
                    CheckMenuItem(
                        GetMenu(self.hwnd),
                        u32::from(id),
                        if self.tray.enabled { 8 } else { 0 },
                    );
                }
            }
            WINDOWS => {
                if self.job.is_some() || self.recording {
                    return Ok(());
                }
                let list = win::visible_windows();
                let choices = std::iter::once(text::DESKTOP.get().to_owned())
                    .chain(
                        list.iter()
                            .map(|(h, pid, title)| format!("{title}  [{h}, PID {pid}]")),
                    )
                    .collect::<Vec<_>>();
                if let Some(selection) = dialog(
                    self.hwnd,
                    text::WINDOW_TARGET.get(),
                    text::WINDOW_TARGET_PROMPT.get(),
                    Input::Choices(&choices, 0),
                    0,
                    None,
                )? {
                    let i = selection.parse::<usize>().unwrap_or(0);
                    self.target = if i == 0 {
                        (0, 0)
                    } else {
                        let (h, pid, _) = &list[i - 1];
                        (*h, *pid)
                    };
                    if i == 0 {
                        self.status_text(text::INPUT_TARGET_DESKTOP);
                    } else {
                        self.status_value(text::INPUT_TARGET, &choices[i]);
                    }
                    self.view.set_target(if i == 0 {
                        text::DESKTOP.get()
                    } else {
                        &list[i - 1].2
                    });
                }
            }
            GEOMETRY => {
                if self.job.is_some() || self.recording {
                    return Ok(());
                }
                let (target, pid) = self.target;
                if target == 0 || win::pid(target).0 != pid {
                    return Err(text::SELECT_WINDOW.get().into());
                }
                let rect = win::rect(target, false)?;
                let initial = format!(
                    "{}, {}, {}, {}",
                    rect.left,
                    rect.top,
                    rect.width(),
                    rect.height()
                );
                if let Some(input) = dialog(
                    self.hwnd,
                    text::GEOMETRY.get(),
                    text::GEOMETRY_PROMPT.get(),
                    Input::Text(&initial),
                    0,
                    None,
                )? {
                    let numbers = input
                        .split(',')
                        .map(|n| n.trim().parse::<i32>())
                        .collect::<std::result::Result<Vec<_>, _>>();
                    let numbers = numbers.map_err(|_| text::GEOMETRY_INVALID.get())?;
                    let [x, y, width, height] = numbers.as_slice() else {
                        return Err(text::GEOMETRY_INVALID.get().into());
                    };
                    if *width <= 0 || *height <= 0 {
                        return Err(text::GEOMETRY_POSITIVE.get().into());
                    }
                    if win::pid(target).0 != pid {
                        return Err(text::WINDOW_CLOSED.get().into());
                    }
                    win::require(
                        unsafe { win::SetWindowPos(target, 0, *x, *y, *width, *height, 0x14) } != 0,
                        "SetWindowPos",
                    )?;
                    self.status_text(text::GEOMETRY_APPLIED);
                }
            }
            TEMPLATES => {
                if self.job.is_some() || self.recording {
                    return Ok(());
                }
                let items = crate::templates::ITEMS;
                let choices: Vec<_> = items
                    .iter()
                    .map(|(name, _)| name.get().to_owned())
                    .collect();
                let Some(index) = dialog(
                    self.hwnd,
                    text::TEMPLATES.get(),
                    text::TEMPLATES_PROMPT.get(),
                    Input::Choices(&choices, 0),
                    0,
                    None,
                )?
                .and_then(|value| value.parse::<usize>().ok()) else {
                    return Ok(());
                };
                if let Some((_, template)) = items.get(index) {
                    crate::templates::insert(self.source, template);
                    self.dirty = true;
                    self.caption();
                    unsafe {
                        // Handle EN_CHANGE after the editor state borrow is released.
                        win::PostMessageW(
                            self.hwnd,
                            0x111,
                            0x0300_0000 | usize::from(SOURCE),
                            self.source,
                        );
                        win::SetFocus(self.source);
                    }
                }
            }
            COORDS => {
                if self.job.is_some() || self.recording {
                    return Ok(());
                }
                let mut p = win::cursor()?;
                if self.target.0 != 0 {
                    win::require(
                        unsafe { win::ScreenToClient(self.target.0, &mut p) } != 0,
                        text::WINDOW_COORDINATES.get(),
                    )?;
                }
                send(
                    self.source,
                    EM_REPLACESEL,
                    1,
                    win::wide(&format!("{}, {}", p.x, p.y)).as_ptr() as isize,
                );
                self.dirty = true;
                self.caption();
            }
            SEARCH => self.search.open()?,
            FIND_NEXT => self.status(self.search.repeat(self.source)),
            GO_TO_ERROR if self.job.is_none() && !self.recording => self.go_to_error()?,
            CLEAR => {
                self.lines.clear();
                self.refresh_log();
            }
            LOG_SAVE => {
                if let Some(path) = file_dialog(self.hwnd, true, Some(Path::new("journal.txt")))? {
                    win::save_file(&path, edit_text(self.log, MAX_SOURCE)?.as_bytes())?;
                }
            }
            TOP => {
                self.pin = !self.pin;
                unsafe {
                    win::SetWindowPos(self.hwnd, if self.pin { -1 } else { -2 }, 0, 0, 0, 0, 3);
                }
            }
            _ => {}
        }
        Ok(())
    }
}
