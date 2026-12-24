//! Damaged files are renamed, not deleted: `name.corrupt-<seconds since 1970>`. An
//! empty one records a loss that left no file behind. They go to the trash only when the
//! user dismisses them.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use ip_model::Guid;

use crate::atomic::sibling;
use crate::error::io_error;
use crate::{Store, StoreError};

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

/// The copies of `path` that were set aside and are still there.
pub(crate) fn all_aside(path: &Path) -> Result<Vec<PathBuf>, StoreError> {
    let folder = path.parent().unwrap_or(Path::new("."));
    if !folder.is_dir() {
        return Ok(Vec::new());
    }
    let start = sibling(path, MARK);
    let start = start.file_name().unwrap_or_default().to_string_lossy();
    let mut copies = Vec::new();
    for entry in fs::read_dir(folder).map_err(io_error("list", folder))? {
        let entry = entry.map_err(io_error("list", folder))?;
        if entry.file_name().to_string_lossy().starts_with(&*start) {
            copies.push(entry.path());
        }
    }
    Ok(copies)
}

/// The latest copy of `path` that was set aside, if any is still there.
pub(crate) fn kept_aside(path: &Path) -> Result<Option<PathBuf>, StoreError> {
    Ok(all_aside(path)?.into_iter().max())
}

/// Whether `name` is that of a damaged copy of `file`: the mark and digits, nothing else.
fn is_aside_of(name: &str, file: &str) -> bool {
    let rest = name
        .strip_prefix(file)
        .and_then(|rest| rest.strip_prefix('.'));
    let seconds = rest.and_then(|rest| rest.strip_prefix(MARK));
    seconds.is_some_and(|text| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit()))
}

impl Store {
    /// Removes the damaged copies set aside from the automatic copy of a profile, which
    /// are of no use once its items are saved or read again. Only regular files: links
    /// are not followed and folders are not entered.
    pub fn remove_damaged_autosaves(&self, profile: &Guid) -> Result<(), StoreError> {
        let copy = self.dir().autosave_items(profile);
        let folder = copy.parent().unwrap_or(Path::new("."));
        let file = copy.file_name().unwrap_or_default().to_string_lossy();
        let entries = match fs::read_dir(folder) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(io_error("list", folder)(error)),
        };
        for entry in entries {
            let entry = entry.map_err(io_error("list", folder))?;
            let path = entry.path();
            let named = entry
                .file_name()
                .to_str()
                .is_some_and(|name| is_aside_of(name, &file));
            if !named
                || !entry
                    .file_type()
                    .map_err(io_error("read", &path))?
                    .is_file()
            {
                continue;
            }
            match fs::remove_file(&path) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => {
                    return Err(io_error("remove", &path)(error));
                }
                _ => {}
            }
        }
        Ok(())
    }
}
