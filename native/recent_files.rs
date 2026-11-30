use crate::win;
use std::{
    ffi::OsString,
    fs::{self, File, OpenOptions},
    io::Read,
    os::windows::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
};

pub(super) const LIMIT: usize = 10;
const MAX_BYTES: u64 = ((32_768 * LIMIT + 1) * 2) as u64;
const BOM: u16 = 0xfeff;
const NEWLINE: u16 = b'\n' as u16;

pub(super) struct RecentFiles {
    file: Option<PathBuf>,
    paths: Vec<PathBuf>,
}

impl RecentFiles {
    pub(super) fn new(file: Option<PathBuf>) -> Self {
        let paths = file.as_deref().map(read).unwrap_or_default();
        Self { file, paths }
    }

    pub(super) fn paths(&self) -> &[PathBuf] {
        &self.paths
    }

    pub(super) fn record(&mut self, path: &Path) {
        if let Some(file) = &self.file
            && let Some(paths) = store(file, path)
        {
            self.paths = paths;
        } else {
            promote(&mut self.paths, path);
        }
    }
}

fn promote(paths: &mut Vec<PathBuf>, path: &Path) {
    paths.retain(|previous| previous != path);
    paths.insert(0, path.to_owned());
    paths.truncate(LIMIT);
}

fn read(file: &Path) -> Vec<PathBuf> {
    let Ok(file) = File::open(file) else {
        return Vec::new();
    };
    let mut bytes = Vec::new();
    if file.take(MAX_BYTES + 1).read_to_end(&mut bytes).is_err() || bytes.len() as u64 > MAX_BYTES {
        return Vec::new();
    }
    let (pairs, remainder) = bytes.as_chunks::<2>();
    if !remainder.is_empty() {
        return Vec::new();
    }
    let units = pairs
        .iter()
        .copied()
        .map(u16::from_le_bytes)
        .collect::<Vec<_>>();
    let Some(units) = units.strip_prefix(&[BOM]) else {
        return Vec::new();
    };
    units
        .split(|&unit| unit == NEWLINE)
        .filter(|line| !line.is_empty() && !line.contains(&0))
        .map(|line| PathBuf::from(OsString::from_wide(line)))
        .filter(|path| path.is_absolute())
        .take(LIMIT)
        .collect()
}

fn store(file: &Path, path: &Path) -> Option<Vec<PathBuf>> {
    fs::create_dir_all(file.parent()?).ok()?;
    // The lock stays on a separate file while save_file replaces the history.
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(file.with_extension("lock"))
        .ok()?;
    lock.lock().ok()?;
    let mut paths = read(file);
    promote(&mut paths, path);
    let bytes: Vec<_> = std::iter::once(BOM)
        .chain(paths.iter().flat_map(|path| {
            path.as_os_str()
                .encode_wide()
                .chain(std::iter::once(NEWLINE))
        }))
        .flat_map(u16::to_le_bytes)
        .collect();
    win::save_file(file, &bytes).ok()?;
    Some(paths)
}
