//! Downloading a release and installing it.

use std::fs;
use std::io::Cursor;
use std::path::Path;

use super::client::body_of;
use super::{Catalog, CatalogError, RegistryEntry, Release};
use crate::install::installed_folder;
use crate::{InstallError, Installed, OpenedArchive, write_hub};

const MAX_DOWNLOAD: u64 = 200 * 1024 * 1024;

impl Catalog {
    /// Downloads the archive of `release` and installs it into `external`, then marks the
    /// folder with the repository. The host of the plugin must have been stopped.
    ///
    /// [`CatalogError::OtherPlugin`] names a folder that may hold something else: the user
    /// can be asked, and [`Catalog::install_over`] called if they agree.
    pub fn install(
        &self,
        entry: &RegistryEntry,
        release: &Release,
        external: &Path,
    ) -> Result<Installed, CatalogError> {
        self.install_agreed(entry, release, external, None)
    }

    /// Like [`Catalog::install`], once the user has agreed to replace the folder `agreed`:
    /// a plugin installed by hand, or marked as coming from another repository.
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
        let download = self.download(entry, release)?;
        let folder = download.folder_name().to_owned();
        download.install(entry, external, agreed, &[&folder])
    }

    /// Downloads the archive of `release` and reads it, without writing anything: the
    /// folder it would install can be judged before [`Download::install`].
    pub fn download(
        &self,
        entry: &RegistryEntry,
        release: &Release,
    ) -> Result<Download, CatalogError> {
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
        let archive = OpenedArchive::new(Cursor::new(body), repo_name)?;
        Ok(Download { archive })
    }
}

/// An archive of the catalogue, downloaded and not installed.
pub struct Download {
    archive: OpenedArchive<Cursor<Vec<u8>>>,
}

impl Download {
    /// The name of the folder it installs.
    pub fn folder_name(&self) -> &str {
        self.archive.folder_name()
    }

    /// Whether it may be installed without asking the user, or with the folder `agreed`:
    /// [`CatalogError::OtherPlugin`] if not. Nothing is written, so that it can be asked
    /// before any host is stopped.
    pub fn check_others(
        &self,
        entry: &RegistryEntry,
        external: &Path,
        agreed: Option<&str>,
    ) -> Result<(), CatalogError> {
        guard_others(entry, self.folder_name(), external, agreed)
    }

    /// Installs it as [`Catalog::install_over`] does, or [`Catalog::install`] without
    /// `agreed`, only if its folder is one of `judged`
    /// ([`crate::OpenedArchive::install`]).
    pub fn install(
        self,
        entry: &RegistryEntry,
        external: &Path,
        agreed: Option<&str>,
        judged: &[&str],
    ) -> Result<Installed, CatalogError> {
        self.check_others(entry, external, agreed)?;
        let done = self.archive.install(external, judged)?;
        write_hub(&done.folder, &entry.repo).map_err(InstallError::from)?;
        Ok(done)
    }
}

/// A plugin installs under the name of its repository (`PLUGIN-REGISTRY.md`); another name
/// is accepted. A folder that is there is written over without asking when its `.hub` names
/// this plugin, or when it has none and is named after the repository. Otherwise the user
/// must have agreed.
fn guard_others(
    entry: &RegistryEntry,
    folder: &str,
    external: &Path,
    agreed: Option<&str>,
) -> Result<(), CatalogError> {
    let installed = installed_folder(external, folder).map_err(InstallError::from)?;
    let Some((existing, files)) = installed else {
        return Ok(());
    };
    let hub = fs::read_to_string(files.join(".hub")).unwrap_or_default();
    let hub = hub.trim();
    let own = match hub {
        "" => existing.eq_ignore_ascii_case(entry.repo_name()),
        mark => entry.is_marked_by(mark),
    };
    if own || agreed.is_some_and(|agreed| agreed.eq_ignore_ascii_case(&existing)) {
        return Ok(());
    }
    Err(CatalogError::OtherPlugin {
        folder: existing,
        hub: (!hub.is_empty()).then(|| hub.to_owned()),
    })
}
