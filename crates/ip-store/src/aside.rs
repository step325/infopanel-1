//! Damaged files are renamed, never deleted: `name.corrupt-<seconds since 1970>`.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::StoreError;
use crate::atomic::sibling;
use crate::error::io_error;

const MARK: &str = "corrupt-";

/// Seconds since 1970.
pub(crate) fn now() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |duration| duration.as_secs())
}

/// `path`, or if it is taken the first of `path-2`, `path-3`… that is free.
pub(crate) fn free_name(path: PathBuf) -> PathBuf {
    if !path.exists() {
        return path;
    }
    let mut number = 2_u64;
    loop {
        let mut name = path.clone().into_os_string();
        name.push(format!("-{number}"));
        let candidate = PathBuf::from(name);
        if !candidate.exists() {
            return candidate;
        }
        number += 1;
    }
}

/// A free name for a damaged copy of `path`.
pub(crate) fn aside_name(path: &Path) -> PathBuf {
    free_name(sibling(path, &format!("{MARK}{}", now())))
}

/// Renames a damaged file and gives its new name.
pub(crate) fn set_aside(path: &Path) -> Result<PathBuf, StoreError> {
    let aside = aside_name(path);
    fs::rename(path, &aside).map_err(io_error("set aside", path))?;
    Ok(aside)
}

/// The latest copy of `path` that was set aside, if any is still there.
pub(crate) fn kept_aside(path: &Path) -> Result<Option<PathBuf>, StoreError> {
    let folder = path.parent().unwrap_or(Path::new("."));
    if !folder.is_dir() {
        return Ok(None);
    }
    let start = sibling(path, MARK);
    let start = start.file_name().unwrap_or_default().to_string_lossy();
    let mut latest = None;
    for entry in fs::read_dir(folder).map_err(io_error("list", folder))? {
        let entry = entry.map_err(io_error("list", folder))?;
        if entry.file_name().to_string_lossy().starts_with(&*start) {
            latest = latest.max(Some(entry.path()));
        }
    }
    Ok(latest)
}
