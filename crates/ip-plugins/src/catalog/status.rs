//! Whether a plugin of the registry is installed, and whether a newer release exists
//! (`PluginBrowserViewModel.cs:171-191`, `PluginBrowserItemViewModel.cs:50-64`).

use super::{RegistryEntry, Release, is_update};
use crate::PluginPackage;

/// What the catalogue shows beside a plugin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    /// Not on this computer.
    NotInstalled,
    /// Installed, and no newer release can be told.
    Installed,
    /// A newer release exists.
    UpdateAvailable {
        /// Version of the manifest.
        installed: String,
        /// Version of the release.
        latest: String,
    },
}

/// The installed package of a plugin of the registry: the one whose `.hub` names it, or
/// else one without a `.hub` whose folder is named after the repository, whatever the case.
/// A `.hub` written by the original holds the name of the plugin in its catalogue.
pub fn installed_package<'a>(
    entry: &RegistryEntry,
    packages: &'a [PluginPackage],
) -> Option<&'a PluginPackage> {
    let by_hub = packages
        .iter()
        .find(|p| p.hub.as_deref().is_some_and(|hub| entry.is_marked_by(hub)));
    by_hub.or_else(|| {
        let name = entry.repo_name();
        // A folder marked for another plugin is not this one, even with the same name.
        packages
            .iter()
            .find(|p| p.hub.is_none() && p.folder_name.eq_ignore_ascii_case(name))
    })
}

/// The status of a plugin, from what is installed and its latest release, if known.
pub fn status_of(
    entry: &RegistryEntry,
    packages: &[PluginPackage],
    latest: Option<&Release>,
) -> Status {
    let Some(package) = installed_package(entry, packages) else {
        return Status::NotInstalled;
    };
    let installed = package
        .info
        .as_ref()
        .and_then(|info| info.version.as_deref());
    match (installed, latest) {
        (Some(installed), Some(latest)) if is_update(&latest.version, installed) => {
            Status::UpdateAvailable {
                installed: installed.to_owned(),
                latest: latest.version.clone(),
            }
        }
        _ => Status::Installed,
    }
}
