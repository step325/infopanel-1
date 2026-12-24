//! Putting a new folder in the place of the installed one, without losing the files the
//! plugin and its user wrote there.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

use super::OLD;

/// Endings of program files: the old ones must go with the old version.
const PROGRAM: [&str; 7] = [
    ".dll",
    ".exe",
    ".pdb",
    ".so",
    ".dylib",
    ".deps.json",
    ".runtimeconfig.json",
];

/// The folder of `external` that Windows would take for `name`, as it is written on disk.
pub(crate) fn existing_folder(external: &Path, name: &str) -> io::Result<Option<String>> {
    let entries = match fs::read_dir(external) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    for entry in entries {
        let entry = entry?;
        let found = entry.file_name().into_string().ok();
        let found = found.filter(|found| found.eq_ignore_ascii_case(name));
        // `is_dir` follows a link: a plugin folder may be a junction to where it is built.
        if found.is_some() && entry.path().is_dir() {
            return Ok(found);
        }
    }
    Ok(None)
}

/// Copies from the installed folder what the new one must not lose: every file it does not
/// bring, except program files and the manifest, and the configuration `*.dll.ini` even
/// when it brings a default one, which the original writes over the user's.
pub(super) fn keep_user_files(old: &Path, new: &Path) -> io::Result<()> {
    for entry in fs::read_dir(old)? {
        let entry = entry?;
        let target = new.join(entry.file_name());
        let kind = entry.file_type()?;
        if kind.is_dir() {
            keep_user_files(&entry.path(), &target)?;
        } else if kind.is_file() && is_kept(&entry.file_name().to_string_lossy(), &target) {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

fn is_kept(name: &str, target: &Path) -> bool {
    let name = name.to_ascii_lowercase();
    if name.ends_with(".dll.ini") {
        return true;
    }
    let program = PROGRAM.iter().any(|ending| name.ends_with(ending));
    !program && name != "plugininfo.ini" && !target.exists()
}

/// Moves `staging` to `external/name`. The installed folder is set aside first and put back
/// if the new one cannot take its place; `recover_installs` does it after a crash.
pub(super) fn swap(external: &Path, name: &str, staging: &Path) -> io::Result<()> {
    let target = external.join(name);
    if !target.exists() {
        return fs::rename(staging, target);
    }
    let old = external.join(format!("{OLD}{name}"));
    if old.exists() {
        fs::remove_dir_all(&old)?;
    }
    fs::rename(&target, &old)?;
    if let Err(error) = fs::rename(staging, &target) {
        fs::rename(&old, &target)?;
        return Err(error);
    }
    // What cannot be deleted now is deleted by `recover_installs`.
    let _ = fs::remove_dir_all(old);
    Ok(())
}
