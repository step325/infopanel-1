//! Dialogs, warnings and messages that are not of one page.

use std::path::Path;

use ip_sensors::pawnio;

pub(crate) const OK: &str = "OK";
pub(crate) const CANCEL: &str = "Cancel";
pub(crate) const DISMISS_NOTICE: &str = "×";

pub(crate) const WARNING_TITLE: &str = "Warning";
pub(crate) const KEEP: &str = "Keep it";
pub(crate) const DISMISS: &str = "Dismiss it";

pub(crate) const PAWNIO_TITLE: &str = "PawniO Driver";
pub(crate) const PAWNIO_STATUS_TITLE: &str = "PawniO Status";
pub(crate) const PAWNIO_DOWNLOAD: &str = "Open download page";

pub(crate) const SAVE_FAILED: &str = "Not saved";
pub(crate) const AUTOSAVE_FAILED: &str = "Automatic copy not written";

pub(crate) fn restored(file: &str, damaged: Option<&Path>) -> String {
    let kept = damaged.map_or_else(String::new, |path| {
        format!(" The damaged file is kept at {}.", path.display())
    });
    format!(
        "The {file} file was damaged or missing and was restored from its backup. \
         The last changes may be lost.{kept}"
    )
}

pub(crate) fn damaged(file: &str, aside: &Path) -> String {
    format!(
        "The {file} file cannot be read and there is no usable backup. It is kept at {}.",
        aside.display()
    )
}

pub(crate) fn startup_removed(why: &str) -> String {
    format!("InfoPanel no longer starts with Windows. {why}")
}

pub(crate) fn damaged_list(copy: &Path) -> String {
    format!(
        "A damaged copy of the profile list is kept at {}. Until you dismiss it, the files \
         of deleted profiles are not cleaned up. Once dismissed it goes to the trash, and \
         what only that list mentions is removed at the next cleanup.",
        copy.display()
    )
}

pub(crate) const LAST_PROFILE: &str = "At least one profile must remain.";
pub(crate) const NO_SUCH_PROFILE: &str = "The profile is no longer in the list.";
pub(crate) const NO_WINDOW: &str = "The window could not be opened";

/// The list of profiles, as [`crate::Warning`] names it to the user.
pub const LIST_FILE: &str = "profile list";
/// The elements of a profile, as [`crate::Warning`] names them to the user.
pub const ITEMS_FILE: &str = "display items";
/// The settings, as [`crate::Warning`] names them to the user.
pub const SETTINGS_FILE: &str = "settings";

pub(crate) fn pawnio_current(status: pawnio::Status) -> String {
    format!("PawniO: {status} is installed and up to date.")
}

/// The questions of `SettingsPage.xaml.cs`; the program no longer installs the driver
/// itself, so it leads to its site.
pub(crate) fn pawnio_missing(status: pawnio::Status) -> String {
    match status {
        pawnio::Status::Outdated(version) => format!(
            "PawniO is outdated (v{version}).\n\nLibreHardwareMonitor requires PawniO \
             v{} or higher.\n\nWould you like to open its download page?",
            pawnio::MINIMUM
        ),
        _ => "PawniO is not installed.\n\nLibreHardwareMonitor requires PawniO for \
              low-level hardware access.\n\nWould you like to open its download page?"
            .to_owned(),
    }
}
