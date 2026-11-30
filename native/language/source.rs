use super::{MAX_SOURCE, Result};
use crate::localization::text;
use std::path::{Path, PathBuf};

pub fn read_text(path: &Path) -> Result<String> {
    use std::io::Read;
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .and_then(|f| f.take(MAX_SOURCE as u64 + 1).read_to_end(&mut bytes))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if bytes.len() > MAX_SOURCE {
        return Err(text::FILE_SIZE.get().into());
    }
    if let Ok(s) = std::str::from_utf8(&bytes) {
        return Ok(s.trim_start_matches('\u{feff}').into());
    }
    crate::win::decode_1251(&bytes)
}

pub(super) trait SourceLoader {
    fn read(&mut self, path: &Path) -> Result<String>;
    fn module(&mut self, name: &str) -> Result<(PathBuf, String)>;
}

pub(super) struct FileSources;

impl SourceLoader for FileSources {
    fn read(&mut self, path: &Path) -> Result<String> {
        read_text(path)
    }

    fn module(&mut self, name: &str) -> Result<(PathBuf, String)> {
        crate::modules::load(name)
    }
}
