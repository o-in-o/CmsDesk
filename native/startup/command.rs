//! Domain rules for the Windows Run entry: no registry or file access here.
use super::Mode;
use std::{
    ffi::OsString,
    os::windows::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
};

pub const WINDOWS_STARTUP: &str = "--windows-startup";
pub const RUN_LAST: &str = "--run-last-script";
/// Windows ignores Run entries longer than 260 characters.
pub const MAX_COMMAND: usize = 260;

/// The startup entry as Windows will execute it.
#[derive(Debug, PartialEq, Eq)]
pub struct Entry {
    pub mode: Mode,
    pub exe: Option<PathBuf>,
}

/// Builds the null-terminated command line; `None` when it is too long for Windows.
pub fn command(exe: &Path, mode: Mode) -> Option<Vec<u16>> {
    let mut command = OsString::from("\"");
    command.push(exe);
    command.push(format!("\" {WINDOWS_STARTUP}"));
    if mode == Mode::Script {
        command.push(format!(" {RUN_LAST}"));
    }
    let command: Vec<_> = command.encode_wide().chain([0]).collect();
    (command.len() <= MAX_COMMAND + 1).then_some(command)
}

/// Reads a Run entry written by any CmsDesk copy or by the user.
pub fn parse(text: &[u16]) -> Entry {
    let suffix: Vec<u16> = format!(" {WINDOWS_STARTUP} {RUN_LAST}")
        .encode_utf16()
        .collect();
    let mode = if text.ends_with(&suffix) {
        Mode::Script
    } else {
        Mode::App
    };
    let quote = u16::from(b'"');
    let exe = text
        .strip_prefix(&[quote])
        .and_then(|rest| rest.split(|&unit| unit == quote).next())
        .filter(|path| !path.is_empty() && text.len() > path.len() + 1)
        .map(|path| PathBuf::from(OsString::from_wide(path)));
    Entry { mode, exe }
}

/// Explorer's StartupApproved flag: an odd first byte means the user disabled the entry.
pub fn disabled(approved: &[u8]) -> bool {
    approved.first().is_some_and(|flag| flag & 1 == 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(command: &[u16]) -> &[u16] {
        &command[..command.len() - 1]
    }

    #[test]
    fn command_quotes_executable_and_parses_back() {
        let exe = Path::new(r"C:\Мои программы\CmsDesk.exe");
        for mode in [Mode::App, Mode::Script] {
            let command = command(exe, mode).unwrap();
            assert_eq!(command.last(), Some(&0));
            let entry = parse(text(&command));
            assert_eq!(entry.mode, mode);
            assert_eq!(entry.exe.as_deref(), Some(exe));
        }
        let app = command(exe, Mode::App).unwrap();
        assert_eq!(
            String::from_utf16(text(&app)).unwrap(),
            format!("\"{}\" {WINDOWS_STARTUP}", exe.display())
        );
        assert!(command(Path::new(&"a".repeat(MAX_COMMAND)), Mode::App).is_none());
    }

    #[test]
    fn foreign_entries_count_as_app_mode_without_a_known_executable() {
        for foreign in ["", "CmsDesk.exe", "\"unterminated", "\"\" x"] {
            let units: Vec<u16> = foreign.encode_utf16().collect();
            assert_eq!(
                parse(&units),
                Entry {
                    mode: Mode::App,
                    exe: None
                }
            );
        }
    }

    #[test]
    fn odd_startup_approved_flags_mean_disabled() {
        assert!(!disabled(&[]));
        assert!(!disabled(&[2, 0, 0, 0]));
        assert!(!disabled(&[6]));
        assert!(disabled(&[3, 0, 0, 0]));
        assert!(disabled(&[7]));
    }
}
