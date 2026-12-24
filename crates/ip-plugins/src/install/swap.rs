//! Putting a new folder in the place of the installed one, without losing the files the
//! plugin and its user wrote there.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

use super::{OLD, discard};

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

/// Added to the name of a default configuration that gave way to the user's.
const DEFAULT: &str = ".new";

/// Copies from the installed folder what the new one must not lose: every file it does not
/// bring, except program files and the manifest, and every configuration `*.ini` even when
/// it brings a default one, which is then left beside it as `*.ini.new`. The original
/// writes the default over the user's.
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
            if target.is_file() {
                let mut aside = target.clone().into_os_string();
                aside.push(DEFAULT);
                fs::rename(&target, aside)?;
            }
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

fn is_kept(name: &str, target: &Path) -> bool {
    let name = name.to_ascii_lowercase();
    // The manifest is of the version; a default set aside before is out of date.
    if name == "plugininfo.ini" || name.ends_with(".ini.new") {
        return false;
    }
    let program = PROGRAM.iter().any(|ending| name.ends_with(ending));
    name.ends_with(".ini") || (!program && !target.exists())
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
        discard(external, &old, name)?;
    }
    fs::rename(&target, &old)?;
    if let Err(error) = fs::rename(staging, &target) {
        fs::rename(&old, &target)?;
        return Err(error);
    }
    // It is not the plugin to put back any more. Should even the renaming fail,
    // `uninstall_plugin` still knows it by its name.
    let _ = discard(external, &old, name);
    Ok(())
}
