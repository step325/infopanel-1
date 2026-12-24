//! Removing a plugin, and tidying up after an install that was interrupted.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

use super::{InstallError, OLD, REMOVED, is_leftover};
use crate::{Origin, PluginPackage};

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
    let aside = external.join(format!("{REMOVED}{}", package.folder_name));
    if aside.exists() {
        fs::remove_dir_all(&aside)?;
    }
    fs::rename(&package.folder, &aside)?;
    // It is no plugin any more; what stays is deleted by `recover_installs`.
    let _ = fs::remove_dir_all(aside);
    Ok(())
}

/// To run at startup, before the search: puts back a plugin whose update was cut in the
/// middle of the swap, and deletes the other leftovers.
pub fn recover_installs(external: &Path) -> io::Result<()> {
    let entries = match fs::read_dir(external) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    for entry in entries.collect::<io::Result<Vec<_>>>()? {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !is_leftover(&name) || !entry.file_type()?.is_dir() {
            continue;
        }
        let previous = name.strip_prefix(OLD).map(|plugin| external.join(plugin));
        match previous.filter(|folder| !folder.exists()) {
            Some(folder) => fs::rename(entry.path(), folder)?,
            None => fs::remove_dir_all(entry.path())?,
        }
    }
    Ok(())
}
