//! Which folder the entries belong to.

use super::{ArchivePlan, Entry};
use crate::install::InstallError;

/// `InfoPanel.` and letters or digits, as the original asks (`PluginMonitor.cs:112, 122`).
fn is_plugin_name(name: &str) -> bool {
    let rest = name.strip_prefix("InfoPanel.");
    rest.is_some_and(|rest| !rest.is_empty() && rest.chars().all(|c| c.is_ascii_alphanumeric()))
}

/// Decides the layout, leaves the paths relative to the plugin folder and looks for the DLL.
pub(super) fn place(
    mut entries: Vec<Entry>,
    fallback: Option<&str>,
) -> Result<ArchivePlan, InstallError> {
    let inside = |entry: &&Entry| entry.is_dir || entry.parts.len() > 1;
    let folder = entries
        .iter()
        .filter(inside)
        .map(|entry| entry.parts[0].clone())
        .find(|first| is_plugin_name(first));
    let folder_name = match folder {
        Some(folder) => {
            strip(&mut entries, &folder)?;
            folder
        }
        None => flat_name(fallback)?,
    };
    let dll = format!("{folder_name}.dll");
    let is_dll =
        |e: &Entry| !e.is_dir && e.parts.len() == 1 && e.parts[0].eq_ignore_ascii_case(&dll);
    if !entries.iter().any(is_dll) {
        return Err(InstallError::MissingDll(folder_name));
    }
    Ok(ArchivePlan {
        folder_name,
        entries,
    })
}

fn flat_name(fallback: Option<&str>) -> Result<String, InstallError> {
    let name = fallback.unwrap_or_default();
    if is_plugin_name(name) {
        Ok(name.to_owned())
    } else {
        Err(InstallError::NotAPlugin(name.to_owned()))
    }
}

/// Takes the folder off every path; an entry beside it refuses the archive.
fn strip(entries: &mut Vec<Entry>, folder: &str) -> Result<(), InstallError> {
    for entry in entries.iter_mut() {
        let under = entry.parts[0].eq_ignore_ascii_case(folder);
        if !under || (entry.parts.len() == 1 && !entry.is_dir) {
            return Err(InstallError::OutsideFolder(entry.name.clone()));
        }
        entry.parts.remove(0);
    }
    entries.retain(|entry| !entry.parts.is_empty());
    Ok(())
}
