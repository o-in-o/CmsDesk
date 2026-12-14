//! Starting CmsDesk, and optionally the last script, when the user signs in to Windows.
mod command;
mod last_run;
mod registry;

pub use command::{RUN_LAST, WINDOWS_STARTUP};
pub use last_run::{load as last_run, remember as remember_run};
pub use registry::{mode, repair, set_mode};
use std::path::PathBuf;

/// Seconds to wait after sign-in before the last script sends any input.
pub const SIGN_IN_DELAY: u32 = 5;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Off,
    App,
    Script,
}

/// The two menu settings that together select a `Mode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setting {
    StartWithWindows,
    RunLastScript,
}

impl Mode {
    /// The mode after the user toggles `setting`; running the last script requires startup.
    pub fn toggled(self, setting: Setting) -> Self {
        match (setting, self) {
            (Setting::StartWithWindows, Self::Off) => Self::App,
            (Setting::StartWithWindows, _) => Self::Off,
            (Setting::RunLastScript, Self::App) => Self::Script,
            (Setting::RunLastScript, Self::Script) => Self::App,
            (Setting::RunLastScript, Self::Off) => Self::Off,
        }
    }
}

/// The saved script and the run options it was last started with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LastRun {
    pub path: PathBuf,
    pub repeats: u32,
    pub delay: u32,
    pub interval: u32,
}

impl LastRun {
    /// The delay for a run at sign-in: never shorter than `SIGN_IN_DELAY`.
    pub fn sign_in_delay(&self) -> u32 {
        self.delay.max(SIGN_IN_DELAY)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggling_settings_follows_the_menu_rules() {
        use Setting::*;
        assert_eq!(Mode::Off.toggled(StartWithWindows), Mode::App);
        assert_eq!(Mode::App.toggled(StartWithWindows), Mode::Off);
        assert_eq!(Mode::Script.toggled(StartWithWindows), Mode::Off);
        assert_eq!(Mode::App.toggled(RunLastScript), Mode::Script);
        assert_eq!(Mode::Script.toggled(RunLastScript), Mode::App);
        assert_eq!(Mode::Off.toggled(RunLastScript), Mode::Off);
    }

    #[test]
    fn sign_in_runs_wait_at_least_the_minimum_delay() {
        let run = |delay| LastRun {
            path: PathBuf::new(),
            repeats: 1,
            delay,
            interval: 0,
        };
        assert_eq!(run(0).sign_in_delay(), SIGN_IN_DELAY);
        assert_eq!(run(SIGN_IN_DELAY + 7).sign_in_delay(), SIGN_IN_DELAY + 7);
    }
}
