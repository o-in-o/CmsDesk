//! Editor side of starting with Windows: the settings menu and the run at sign-in.
use super::*;
use crate::startup::{self, LastRun, Mode, Setting};

const MF_STRING: u32 = 0;

impl Editor {
    pub(super) fn toggle_startup(&self, id: u16) -> Result<()> {
        let setting = if id == START_WITH_WINDOWS {
            Setting::StartWithWindows
        } else {
            Setting::RunLastScript
        };
        let next = startup::mode()?.toggled(setting);
        startup::set_mode(next)?;
        Self::show_startup(unsafe { GetMenu(self.hwnd) }, next);
        Ok(())
    }

    /// Shows the current mode and the name of the script that will run.
    pub(super) fn show_startup(menu: Handle, mode: Mode) {
        let mut label = text::RUN_LAST_AT_STARTUP.get().to_owned();
        if let Some(name) = startup::last_run()
            .as_ref()
            .and_then(|run| run.path.file_name())
        {
            label = format!("{label}\t{}", name.to_string_lossy().replace('&', "&&"));
        }
        let enabled = mode != Mode::Off;
        let id = u32::from(RUN_LAST_AT_STARTUP);
        unsafe {
            ModifyMenuW(
                menu,
                id,
                MF_STRING,
                usize::from(RUN_LAST_AT_STARTUP),
                win::wide(&label).as_ptr(),
            );
            CheckMenuItem(
                menu,
                START_WITH_WINDOWS.into(),
                if enabled { MF_CHECKED } else { 0 },
            );
            CheckMenuItem(menu, id, if mode == Mode::Script { MF_CHECKED } else { 0 });
            EnableMenuItem(menu, id, if enabled { 0 } else { MF_GRAYED });
        }
    }

    /// The options to remember when a job runs the saved file unchanged.
    pub(super) fn run_to_remember(&self, check: bool, step: bool) -> Option<LastRun> {
        let path = self
            .path
            .clone()
            .filter(|_| !check && !step && !self.is_modified())?;
        let options = self.run_options;
        Some(LastRun {
            path,
            repeats: options.repeats,
            delay: options.delay,
            interval: options.interval,
        })
    }

    pub(super) fn remember_run(&mut self, run: &LastRun) -> bool {
        match startup::remember_run(run) {
            Ok(()) => {
                let menu = unsafe { GetMenu(self.hwnd) };
                Self::show_startup(menu, startup::mode().unwrap_or_default());
                false
            }
            Err(message) => {
                self.append_log(text::REMEMBER_SCRIPT_ERROR.with(message));
                true
            }
        }
    }

    /// Repairs a moved executable's entry and, at sign-in, runs the last script.
    pub(super) fn start_from_windows(&mut self, run_last: bool) {
        if let Err(message) = startup::repair() {
            self.status(&message);
        }
        if !run_last {
            return;
        }
        let Some(run) = startup::last_run() else {
            return;
        };
        if self.is_modified() {
            self.status_text(text::STARTUP_DRAFT_RECOVERED);
            return;
        }
        if let Err(message) = self.run_at_sign_in(&run) {
            self.status_value(text::STARTUP_SCRIPT_ERROR, message);
        }
    }

    fn run_at_sign_in(&mut self, run: &LastRun) -> Result<()> {
        self.load(run.path.clone())?;
        let options = RunOptions {
            repeats: run.repeats,
            delay: run.delay,
            interval: run.interval,
        };
        self.run_options = RunOptions {
            delay: run.sign_in_delay(),
            ..options
        };
        let started = self.start_job(false, false, false);
        self.run_options = options;
        if let Some(job) = &mut self.job {
            job.remember = None;
        }
        started
    }
}
