use crate::{
    language::{MAX_SOURCE, Result},
    win,
};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read},
    os::windows::{
        ffi::{OsStrExt, OsStringExt},
        fs::OpenOptionsExt,
    },
    path::{Path, PathBuf},
};

const MAGIC: &[u8] = b"CMSDESK-DRAFT-1";
const MAX_PATH_BYTES: usize = 65_536;

pub(super) struct Draft {
    pub path: Option<PathBuf>,
    pub source: String,
}

pub(super) struct Recovery {
    file: PathBuf,
    _lock: File,
    written: Vec<u8>,
}

impl Recovery {
    pub fn open(dir: &Path, offer_recovery: bool) -> Result<(Self, Option<Draft>)> {
        fs::create_dir_all(dir).map_err(|error| error.to_string())?;
        if offer_recovery {
            let mut candidates = Vec::new();
            for entry in fs::read_dir(dir)
                .map_err(|error| error.to_string())?
                .flatten()
            {
                let path = entry.path();
                if path.extension().is_some_and(|ext| ext == "draft")
                    && let Ok(modified) = entry.metadata().and_then(|meta| meta.modified())
                {
                    candidates.push((modified, path));
                }
            }
            candidates.sort_unstable();
            for (_, path) in candidates.into_iter().rev() {
                if let Ok(mut recovery) = Self::lock(path)
                    && let Ok(draft) = recovery.read()
                {
                    return Ok((recovery, Some(draft)));
                }
            }
        }
        for index in 0..1024 {
            let path = dir.join(format!("editor-{index}.draft"));
            if !path.exists()
                && let Ok(recovery) = Self::lock(path)
            {
                // A former owner can publish a draft between the existence check and locking.
                if !recovery.file.exists() {
                    return Ok((recovery, None));
                }
            }
        }
        Err("No recovery slot available".into())
    }

    fn lock(file: PathBuf) -> io::Result<Self> {
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .share_mode(0)
            .open(file.with_extension("lock"))?;
        Ok(Self {
            file,
            _lock: lock,
            written: Vec::new(),
        })
    }

    fn read(&mut self) -> io::Result<Draft> {
        let invalid = || io::Error::from(io::ErrorKind::InvalidData);
        File::open(&self.file)?
            .take((MAX_SOURCE + MAX_PATH_BYTES + MAGIC.len() + 5) as u64)
            .read_to_end(&mut self.written)?;
        let bytes = self.written.strip_prefix(MAGIC).ok_or_else(invalid)?;
        let (length, rest) = bytes.split_at_checked(4).ok_or_else(invalid)?;
        let length = u32::from_le_bytes(length.try_into().unwrap()) as usize;
        if length > MAX_PATH_BYTES || !length.is_multiple_of(2) {
            return Err(invalid());
        }
        let (path, source) = rest.split_at_checked(length).ok_or_else(invalid)?;
        if source.len() > MAX_SOURCE {
            return Err(invalid());
        }
        let wide = path
            .as_chunks::<2>()
            .0
            .iter()
            .copied()
            .map(u16::from_le_bytes)
            .collect::<Vec<_>>();
        let path = (!wide.is_empty()).then(|| PathBuf::from(std::ffi::OsString::from_wide(&wide)));
        let source = std::str::from_utf8(source)
            .map_err(|_| invalid())?
            .to_owned();
        Ok(Draft { path, source })
    }

    pub fn write(&mut self, path: Option<&Path>, source: &str) -> Result<()> {
        let path = path.map_or_else(Vec::new, |path| {
            path.as_os_str()
                .encode_wide()
                .flat_map(u16::to_le_bytes)
                .collect()
        });
        if path.len() > MAX_PATH_BYTES || source.len() > MAX_SOURCE {
            return Err(crate::localization::text::SCRIPT_TOO_LARGE.get().into());
        }
        let mut bytes = Vec::with_capacity(MAGIC.len() + 4 + path.len() + source.len());
        bytes.extend_from_slice(MAGIC);
        bytes.extend_from_slice(&(path.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&path);
        bytes.extend_from_slice(source.as_bytes());
        if bytes != self.written {
            win::save_file(&self.file, &bytes)?;
            self.written = bytes;
        }
        Ok(())
    }

    pub fn clear(&mut self) -> Result<()> {
        if !self.written.is_empty() {
            match fs::remove_file(&self.file) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error.to_string()),
            }
            self.written.clear();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_and_abandoned_drafts_stay_separate() {
        let dir = std::env::temp_dir().join(format!("cmsdesk-recovery-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("Сценарий.cms");
        let (mut original, draft) = Recovery::open(&dir, true).unwrap();
        assert!(draft.is_none());
        original.write(Some(&path), "PRINT(\"черновик\")").unwrap();
        let (mut other, draft) = Recovery::open(&dir, true).unwrap();
        assert!(draft.is_none());
        other.write(None, "PRINT(2)").unwrap();

        drop(original);
        let (mut recovered, draft) = Recovery::open(&dir, true).unwrap();
        let draft = draft.unwrap();
        assert_eq!(draft.path.as_deref(), Some(path.as_path()));
        assert_eq!(draft.source, "PRINT(\"черновик\")");
        assert!(!path.exists());
        recovered.clear().unwrap();
        drop(recovered);
        drop(other);
        let (mut remaining, draft) = Recovery::open(&dir, true).unwrap();
        assert_eq!(draft.unwrap().source, "PRINT(2)");
        remaining.clear().unwrap();
        drop(remaining);
        assert!(Recovery::open(&dir, true).unwrap().1.is_none());
        fs::remove_dir_all(&dir).unwrap();
    }
}
