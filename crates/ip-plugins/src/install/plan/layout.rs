//! Which folder the entries belong to.

use super::{ArchivePlan, Entry};
use crate::install::InstallError;

/// `InfoPanel.` and letters or digits, as the original asks (`PluginMonitor.cs:112, 122`).
fn is_plugin_name(name: &str) -> bool {
    let rest = name.strip_prefix("InfoPanel.");
    rest.is_some_and(|rest| !rest.is_empty() && rest.chars().all(|c| c.is_ascii_alphanumeric()))
}

/// Whether `entry` is the DLL of the plugin `folder`, directly in it.
fn is_main_dll(entry: &Entry, folder: &str) -> bool {
    let dll = format!("{folder}.dll");
    !entry.is_dir && entry.parts.len() == 1 && entry.parts[0].eq_ignore_ascii_case(&dll)
}

/// The plugin folder inside the archive, if its files are not at the root: with the DLL of
/// `fallback` there, a folder of such a name is only a part of that plugin.
fn inner_folder(entries: &[Entry], fallback: Option<&str>) -> Option<String> {
    let flat = fallback
        .is_some_and(|name| is_plugin_name(name) && entries.iter().any(|e| is_main_dll(e, name)));
    let inside = |entry: &&Entry| entry.is_dir || entry.parts.len() > 1;
    let folders = entries.iter().filter(inside).map(|entry| &entry.parts[0]);
    let mut folders = folders.filter(|first| !flat && is_plugin_name(first));
    folders.next().cloned()
}

/// Decides the layout, leaves the paths relative to the plugin folder and looks for the DLL.
pub(super) fn place(
    mut entries: Vec<Entry>,
    fallback: Option<&str>,
) -> Result<(ArchivePlan, Entry), InstallError> {
    let mut skipped = Vec::new();
    let folder_name = match inner_folder(&entries, fallback) {
        Some(folder) => {
            skipped = strip(&mut entries, &folder)?;
            folder
        }
        None => flat_name(fallback)?,
    };
    let main = entries.iter().find(|e| is_main_dll(e, &folder_name));
    let Some(main) = main.cloned() else {
        return Err(InstallError::MissingDll(folder_name));
    };
    let plan = ArchivePlan {
        folder_name,
        entries,
        skipped,
        newer_runtime: None,
    };
    Ok((plan, main))
}

fn flat_name(fallback: Option<&str>) -> Result<String, InstallError> {
    let name = fallback.unwrap_or_default();
    if is_plugin_name(name) {
        Ok(name.to_owned())
    } else {
        Err(InstallError::NotAPlugin(name.to_owned()))
    }
}

/// Takes the folder off every path. An entry beside it is left out and returned, never
/// written; one of another plugin folder refuses the archive.
fn strip(entries: &mut Vec<Entry>, folder: &str) -> Result<Vec<String>, InstallError> {
    let under = |entry: &Entry| {
        entry.parts[0].eq_ignore_ascii_case(folder) && (entry.parts.len() > 1 || entry.is_dir)
    };
    let (inside, beside): (Vec<_>, Vec<_>) = std::mem::take(entries).into_iter().partition(under);
    let foreign = |entry: &&Entry| {
        let first = &entry.parts[0];
        let is_folder = entry.is_dir || entry.parts.len() > 1;
        is_folder && is_plugin_name(first) && !first.eq_ignore_ascii_case(folder)
    };
    if let Some(entry) = beside.iter().find(foreign) {
        return Err(InstallError::OutsideFolder(entry.name.clone()));
    }
    entries.extend(inside.into_iter().filter_map(|mut entry| {
        entry.parts.remove(0);
        (!entry.parts.is_empty()).then_some(entry)
    }));
    Ok(beside.into_iter().map(|entry| entry.name).collect())
}
