use super::*;
use crate::language::MAX_ARRAY;
use crate::localization::text;

pub fn save_file(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::{
        fs,
        io::Write,
        sync::atomic::{AtomicU32, Ordering},
    };
    static ID: AtomicU32 = AtomicU32::new(0);
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(format!(
        ".{}.{}.tmp",
        std::process::id(),
        ID.fetch_add(1, Ordering::Relaxed)
    ));
    let temporary = std::path::PathBuf::from(temporary);
    let mut file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&temporary)
        .map_err(|e| e.to_string())?;
    let written = file.write_all(bytes).map_err(|e| e.to_string());
    drop(file);
    let moved = written.and_then(|_| {
        require(
            unsafe { MoveFileExW(wide_path(&temporary).as_ptr(), wide_path(path).as_ptr(), 1) }
                != 0,
            text::SAVE_FILE.get(),
        )
    });
    if moved.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    moved
}

pub fn find_files(mask: &Path, dirs: bool) -> Result<Vec<String>> {
    let Some(pattern) = mask.file_name() else {
        return Err(text::EXPECTED_FILE_PATTERN.get().into());
    };
    let pattern = pattern.to_string_lossy().to_lowercase();
    let dir = mask.parent().unwrap_or_else(|| Path::new("."));
    let mut values = vec![];
    for entry in std::fs::read_dir(dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.file_type().map_err(|e| e.to_string())?.is_dir() == dirs
            && wildcard(
                if pattern == "*.*" { "*" } else { &pattern },
                &name.to_lowercase(),
            )
        {
            if values.len() >= MAX_ARRAY {
                return Err(text::TOO_MANY_FILES.get().into());
            }
            values.push(name);
        }
    }
    values.sort();
    Ok(values)
}

fn wildcard(pattern: &str, s: &str) -> bool {
    let pattern: Vec<_> = pattern.chars().collect();
    let s: Vec<_> = s.chars().collect();
    let (mut i, mut j, mut after_star, mut start_match) = (0, 0, None, 0);
    while j < s.len() {
        if pattern.get(i).is_some_and(|&c| c == '?' || c == s[j]) {
            i += 1;
            j += 1;
        } else if pattern.get(i) == Some(&'*') {
            i += 1;
            after_star = Some(i);
            start_match = j;
        } else if let Some(next) = after_star {
            start_match += 1;
            j = start_match;
            i = next;
        } else {
            return false;
        }
    }
    pattern[i..].iter().all(|&c| c == '*')
}
