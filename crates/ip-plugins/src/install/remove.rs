//! Removing a plugin, and tidying up after an install that was interrupted.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use super::{InstallError, OLD, discard, is_leftover};
use crate::{Origin, PluginPackage, Problem};

/// Deletes the folder of an added plugin, whose host must have been stopped. Its line of
/// `plugins.bin` is for the caller to remove; its `.config.json` stays.
///
/// A folder that cannot be moved, because a file in it is locked, is an error the user sees:
/// the original only logs it and shows the plugin as gone.
pub fn uninstall_plugin(external: &Path, package: &PluginPackage) -> Result<(), InstallError> {
    if package.origin == Origin::Bundled {
        return Err(InstallError::Bundled);
    }
    if package.folder.parent() != Some(external) {
        return Err(InstallError::NotInPluginFolder);
    }
    // What an update could not delete of the previous version goes first: without the
    // plugin it would be put back in its place.
    let name = &package.folder_name;
    let previous = external.join(format!("{OLD}{name}"));
    if previous.exists() {
        discard(external, &previous, name)?;
    }
    discard(external, &package.folder, name)?;
    Ok(())
}

/// To run at startup, before the search: first puts back every plugin whose update was cut
/// in the middle of the swap, then deletes the other leftovers. Each is on its own; what
/// could not be done is returned, to be told to the user, and is tried again next time.
pub fn recover_installs(external: &Path) -> Vec<Problem> {
    let mut problems = Vec::new();
    let mut rest = Vec::new();
    for (name, path) in leftovers(external, &mut problems) {
        let previous = name.strip_prefix(OLD).map(|plugin| external.join(plugin));
        match previous.filter(|folder| !folder.exists()) {
            Some(folder) => note(&mut problems, fs::rename(&path, folder), path),
            None => rest.push(path),
        }
    }
    for path in rest {
        note(&mut problems, fs::remove_dir_all(&path), path);
    }
    problems
}

/// The folders an install has left, with their names. A link counts, as a plugin folder
/// may be one; deleting it takes away the link only.
fn leftovers(external: &Path, problems: &mut Vec<Problem>) -> Vec<(String, PathBuf)> {
    let listed = fs::read_dir(external).and_then(|entries| entries.collect::<io::Result<Vec<_>>>());
    let entries = listed.unwrap_or_else(|error| {
        if error.kind() != ErrorKind::NotFound {
            note(problems, Err(error), external.to_owned());
        }
        Vec::new()
    });
    entries
        .into_iter()
        .filter(|entry| {
            let kind = entry.file_type();
            kind.is_ok_and(|kind| kind.is_dir() || kind.is_symlink())
        })
        .map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            (name, entry.path())
        })
        .filter(|(name, _)| is_leftover(name))
        .collect()
}

fn note(problems: &mut Vec<Problem>, done: io::Result<()>, path: PathBuf) {
    if let Err(error) = done {
        problems.push(Problem { path, error });
    }
}
