//! Reads and writes the startup entry through the Windows registry adapter.
use super::{Mode, command};
use crate::{
    language::Result,
    localization::text,
    win::registry::{self, REG_BINARY},
};
use std::io;

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const APPROVED_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const VALUE: &str = "CmsDesk";

/// The mode Windows will apply at sign-in; an entry disabled in Task Manager is `Off`.
pub fn mode() -> Result<Mode> {
    Ok(entry()?.map_or(Mode::Off, |entry| entry.mode))
}

pub fn set_mode(mode: Mode) -> Result<()> {
    if mode == Mode::Off {
        registry::delete_user_value(RUN_KEY, VALUE).map_err(error)?;
    } else {
        let exe = std::env::current_exe().map_err(error)?;
        let command = command::command(&exe, mode).ok_or(text::STARTUP_PATH_TOO_LONG.get())?;
        registry::set_user_string(RUN_KEY, VALUE, &command).map_err(error)?;
    }
    // Without the flag Windows treats the entry as enabled again.
    registry::delete_user_value(APPROVED_KEY, VALUE).map_err(error)
}

/// Points the entry at this executable when the one it names no longer exists.
pub fn repair() -> Result<()> {
    match entry()? {
        Some(entry) if entry.exe.as_deref().is_some_and(|exe| !exe.exists()) => {
            set_mode(entry.mode)
        }
        _ => Ok(()),
    }
}

fn entry() -> Result<Option<command::Entry>> {
    let Some(value) = registry::user_value(RUN_KEY, VALUE).map_err(error)? else {
        return Ok(None);
    };
    let approved = registry::user_value(APPROVED_KEY, VALUE).map_err(error)?;
    if approved.is_some_and(|flag| flag.kind == REG_BINARY && command::disabled(&flag.data)) {
        return Ok(None);
    }
    Ok(Some(value.text().map_or(
        command::Entry {
            mode: Mode::App,
            exe: None,
        },
        |text| command::parse(&text),
    )))
}

fn error(error: io::Error) -> String {
    text::STARTUP_SETTING_ERROR.with(error)
}
