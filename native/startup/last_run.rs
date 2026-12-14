//! Stores the last script run from the editor, with its run options, for the next sign-in.
use super::LastRun;
use crate::{language::Result, localization, win};
use std::{
    ffi::OsString,
    fs::{self, File},
    io::Read,
    os::windows::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
};

const HEADER: usize = 12;
const MAX_BYTES: usize = HEADER + 32_767 * 2;

pub fn load() -> Option<LastRun> {
    read(&file()?)
}

pub fn remember(run: &LastRun) -> Result<()> {
    let Some(file) = file() else {
        return Ok(());
    };
    if read(&file).as_ref() == Some(run) {
        return Ok(());
    }
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir).map_err(|error| error.to_string())?;
    }
    win::save_file(&file, &encode(run))
}

fn file() -> Option<PathBuf> {
    Some(localization::settings_dir()?.join("last-run-script.bin"))
}

fn read(file: &Path) -> Option<LastRun> {
    let mut bytes = Vec::new();
    File::open(file)
        .ok()?
        .take(MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    decode(&bytes)
}

fn encode(run: &LastRun) -> Vec<u8> {
    [run.repeats, run.delay, run.interval]
        .into_iter()
        .flat_map(u32::to_le_bytes)
        .chain(
            run.path
                .as_os_str()
                .encode_wide()
                .flat_map(u16::to_le_bytes),
        )
        .collect()
}

fn decode(bytes: &[u8]) -> Option<LastRun> {
    if bytes.len() > MAX_BYTES {
        return None;
    }
    let (header, path) = bytes.split_at_checked(HEADER)?;
    let (numbers, _) = header.as_chunks::<4>();
    let [repeats, delay, interval] = [0, 1, 2].map(|i| u32::from_le_bytes(numbers[i]));
    let (pairs, remainder) = path.as_chunks::<2>();
    let units: Vec<_> = pairs.iter().copied().map(u16::from_le_bytes).collect();
    let path = PathBuf::from(OsString::from_wide(&units));
    (remainder.is_empty() && !units.contains(&0) && path.is_absolute()).then_some(LastRun {
        path,
        repeats,
        delay,
        interval,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_run_round_trips_paths_and_options_and_ignores_invalid_data() {
        let file =
            std::env::temp_dir().join(format!("cmsdesk-last-script-{}.bin", std::process::id()));
        assert_eq!(read(&file), None);
        let run = LastRun {
            path: r"C:\Сценарии\последний сценарий.cms".into(),
            repeats: 0,
            delay: 3,
            interval: 60,
        };
        win::save_file(&file, &encode(&run)).unwrap();
        assert_eq!(read(&file), Some(run.clone()));
        let relative = LastRun {
            path: "relative.cms".into(),
            ..run.clone()
        };
        assert_eq!(decode(&encode(&relative)), None);
        let mut odd = encode(&run);
        odd.push(1);
        assert_eq!(decode(&odd), None);
        assert_eq!(decode(&[1; HEADER - 1]), None);
        fs::remove_file(file).unwrap();
    }
}
