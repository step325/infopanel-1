//! Writes that leave either the old content or the new one, never half of either.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use crate::error::io_error;
use crate::{DataDir, StoreError};

/// The content of a file; `None` when there is no file.
pub(crate) fn read_optional(path: &Path) -> Result<Option<Vec<u8>>, StoreError> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(io_error("read", path)(error)),
    }
}

/// `path` with `.suffix` added to its name.
pub(crate) fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".");
    name.push(suffix);
    path.with_file_name(name)
}

/// Where the previous version of a file is kept.
pub(crate) fn backup_of(path: &Path) -> PathBuf {
    sibling(path, "bak")
}

/// A name for a temporary file beside `path`, which nobody else is using.
pub(crate) fn temporary_of(path: &Path) -> PathBuf {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let next = NEXT.fetch_add(1, Ordering::Relaxed);
    sibling(path, &format!("{}-{next}.tmp", std::process::id()))
}

/// Replaces the content of `path`, keeping the previous one in [`backup_of`]. Content
/// that does not change is not written, so that the backup stays an older version.
pub(crate) fn save(dir: &DataDir, path: &Path, bytes: &[u8]) -> Result<(), StoreError> {
    let previous = dir.read(path)?;
    if previous.as_deref() == Some(bytes) {
        return Ok(());
    }
    if let Some(previous) = previous {
        let backup = backup_of(path);
        replace(dir, &backup, &previous)?;
        keep_date(path, &backup);
    }
    replace(dir, path, bytes)
}

/// Gives `copy` the date of the file it was copied from: its content is no newer, and
/// whoever compares dates must not think so. A date that cannot be set is no reason to
/// fail a copy that has been written.
pub(crate) fn keep_date(source: &Path, copy: &Path) {
    let Ok(written) = fs::metadata(source).and_then(|data| data.modified()) else {
        return;
    };
    // Ignored on purpose, see above.
    let _ = File::options()
        .write(true)
        .open(copy)
        .and_then(|file| file.set_modified(written));
}

/// Writes `target` as a new file with the content, permissions and date of `source`.
/// Nothing already there is written into, whatever it is or points to.
pub(crate) fn copy_new(source: &Path, target: &Path) -> io::Result<()> {
    copy_new_with(source, target, |from, to| io::copy(from, to).map(drop))
}

/// [`copy_new`], with `fill` writing the content of the new file from the old one.
pub(crate) fn copy_new_with(
    source: &Path,
    target: &Path,
    fill: impl FnOnce(&mut File, &mut File) -> io::Result<()>,
) -> io::Result<()> {
    let mut from = File::open(source)?;
    let about = from.metadata()?;
    let mut to = File::create_new(target)?;
    fill(&mut from, &mut to)?;
    to.set_permissions(about.permissions())?;
    // A date that cannot be set is no reason to fail a copy, as in `keep_date`.
    if let Ok(written) = about.modified() {
        drop(to.set_modified(written));
    }
    Ok(())
}

/// Replaces the content of `path`, in the data folder, through a temporary file beside
/// it.
pub(crate) fn replace(dir: &DataDir, path: &Path, bytes: &[u8]) -> Result<(), StoreError> {
    dir.prepare_write(path)?;
    write_through(path, |file| {
        file.write_all(bytes).map_err(io_error("write", path))
    })
}

/// Lets `fill` write a temporary file, then puts it in the place of `path`, whose folder
/// is there already.
pub(crate) fn write_through(
    path: &Path,
    fill: impl FnOnce(&mut File) -> Result<(), StoreError>,
) -> Result<(), StoreError> {
    let folder = path.parent().unwrap_or(Path::new("."));
    let temporary = temporary_of(path);
    let mut file = File::create_new(&temporary).map_err(io_error("create", &temporary))?;
    let written = fill(&mut file)
        .and_then(|()| file.sync_all().map_err(io_error("write", &temporary)))
        .and_then(|()| {
            drop(file);
            fs::rename(&temporary, path).map_err(io_error("replace", path))
        });
    match written {
        Ok(()) => sync_folder(folder),
        // The error of the write matters more than that of the tidying up.
        Err(_) => drop(fs::remove_file(&temporary)),
    }
    written
}

/// Makes the new name last through a power cut, where the system allows asking.
fn sync_folder(folder: &Path) {
    if let Ok(folder) = File::open(folder) {
        drop(folder.sync_all());
    }
}
