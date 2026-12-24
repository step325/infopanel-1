//! Downloading a release and installing it.

use std::fs;
use std::io::Cursor;
use std::path::Path;

use super::client::body_of;
use super::{Catalog, CatalogError, RegistryEntry, Release};
use crate::install::existing_folder;
use crate::{InstallError, Installed, Limits, inspect_archive, install_archive, write_hub};

const MAX_DOWNLOAD: u64 = 200 * 1024 * 1024;

impl Catalog {
    /// Downloads the archive of `release` and installs it into `external`, then marks the
    /// folder with the repository. The host of the plugin must have been stopped.
    ///
    /// [`CatalogError::OtherPlugin`] names a folder that holds something else: the user can
    /// be asked, and [`Catalog::install_over`] called if they agree.
    pub fn install(
        &self,
        entry: &RegistryEntry,
        release: &Release,
        external: &Path,
    ) -> Result<Installed, CatalogError> {
        self.install_agreed(entry, release, external, None)
    }

    /// Like [`Catalog::install`], once the user has agreed to replace the folder `agreed`,
    /// which nothing says came from the catalogue: a plugin installed by hand.
    pub fn install_over(
        &self,
        entry: &RegistryEntry,
        release: &Release,
        external: &Path,
        agreed: &str,
    ) -> Result<Installed, CatalogError> {
        self.install_agreed(entry, release, external, Some(agreed))
    }

    fn install_agreed(
        &self,
        entry: &RegistryEntry,
        release: &Release,
        external: &Path,
        agreed: Option<&str>,
    ) -> Result<Installed, CatalogError> {
        let asset = release.asset.as_ref().ok_or(CatalogError::NoDownload)?;
        if !asset.url.starts_with("https://github.com/") {
            return Err(CatalogError::UntrustedUrl);
        }
        if asset.size > MAX_DOWNLOAD {
            return Err(InstallError::TooLarge.into());
        }
        let body = body_of(self.fetch.get(&asset.url, MAX_DOWNLOAD)?)?;
        if u64::try_from(body.len()) != Ok(asset.size) {
            return Err(CatalogError::Incomplete);
        }
        let repo_name = Some(entry.repo_name());
        let plan = inspect_archive(Cursor::new(&body), repo_name, Limits::default())?;
        guard_others(entry, &plan.folder_name, external, agreed)?;
        let done = install_archive(external, Cursor::new(body), repo_name)?;
        write_hub(&done.folder, &entry.repo).map_err(InstallError::from)?;
        Ok(done)
    }
}

/// A plugin installs under the name of its repository (`PLUGIN-REGISTRY.md`). Another
/// name is accepted, but to write over a folder that is there its `.hub` must name this
/// plugin, or, having none, the user must have agreed.
fn guard_others(
    entry: &RegistryEntry,
    folder: &str,
    external: &Path,
    agreed: Option<&str>,
) -> Result<(), CatalogError> {
    if folder.eq_ignore_ascii_case(entry.repo_name()) {
        return Ok(());
    }
    let Some(existing) = existing_folder(external, folder).map_err(InstallError::from)? else {
        return Ok(());
    };
    let hub = fs::read_to_string(external.join(&existing).join(".hub")).unwrap_or_default();
    let accepted = match hub.trim() {
        "" => agreed.is_some_and(|agreed| agreed.eq_ignore_ascii_case(&existing)),
        mark => entry.is_marked_by(mark),
    };
    if accepted {
        Ok(())
    } else {
        Err(CatalogError::OtherPlugin(existing))
    }
}
