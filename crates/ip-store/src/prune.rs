//! Moving away the files of profiles that are gone, as `ConfigModel.SaveProfiles` and
//! `FileUtil.CleanupAssets` delete them, but only when the list of profiles is sure.

use std::fs;
use std::path::{Path, PathBuf};

use ip_model::{Guid, Listed, Profiles, read_profiles};

use crate::aside::{aside_name, kept_aside};
use crate::atomic::{read_optional, replace};
use crate::error::io_error;
use crate::trash::{PruneReport, Trash};
use crate::unused::unused_assets;
use crate::{DataDir, Store, StoreError};

/// Why nothing was moved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PruneSkip {
    /// There is no `profiles.xml`.
    NoProfileList,
    /// `profiles.xml` cannot be read.
    UnreadableList,
    /// It holds no profile.
    NoProfiles,
    /// It holds a profile that cannot be read, whose files cannot be told apart.
    UnknownProfile,
    /// A damaged copy of the list, here the latest, is still there: see
    /// [`Store::dismiss_damaged_list`].
    DamagedListKept(PathBuf),
}

/// What [`Store::prune`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Prune {
    /// The orphans are in the trash.
    Done(PruneReport),
    /// Nothing was touched.
    Skipped(PruneSkip),
}

/// The profiles of `profiles.xml` itself, never of its backup.
fn listed(path: &Path) -> Result<Result<Vec<Guid>, PruneSkip>, StoreError> {
    let Some(bytes) = read_optional(path)? else {
        return Ok(Err(PruneSkip::NoProfileList));
    };
    let Ok(list) = read_profiles(&bytes) else {
        return Ok(Err(PruneSkip::UnreadableList));
    };
    if list.profiles.is_empty() {
        return Ok(Err(PruneSkip::NoProfiles));
    }
    if let Some(copy) = kept_aside(path)? {
        return Ok(Err(PruneSkip::DamagedListKept(copy)));
    }
    let guids = list.profiles.iter().map(|profile| match profile {
        Listed::Known(profile) => Some(profile.guid),
        Listed::Opaque(_) => None,
    });
    Ok(guids
        .collect::<Option<_>>()
        .ok_or(PruneSkip::UnknownProfile))
}

/// The entries of a folder, none if there is no folder.
pub(crate) fn entries(folder: &Path) -> Result<Vec<PathBuf>, StoreError> {
    if !folder.is_dir() {
        return Ok(Vec::new());
    }
    let found = fs::read_dir(folder).and_then(|found| {
        let paths = found.map(|entry| entry.map(|entry| entry.path()));
        paths.collect::<std::io::Result<Vec<_>>>()
    });
    found.map_err(io_error("list", folder))
}

/// Whether the name starts with the identifier of a profile, as the program writes it,
/// and that profile is not listed. What has any other name is not ours to move.
fn orphan(path: &Path, listed: &[Guid]) -> bool {
    let name = path.file_name().and_then(|name| name.to_str());
    let start = name.and_then(|name| name.split('.').next()).unwrap_or("");
    let guid = start.parse::<Guid>().ok();
    let guid = guid.filter(|guid| guid.to_string().eq_ignore_ascii_case(start));
    guid.is_some_and(|guid| !listed.contains(&guid))
}

/// To be called before a list is written where there is none: if it leaves out profiles
/// whose items are there, their list was lost. An empty damaged copy records it, so
/// that no pruning sweeps their files.
pub(crate) fn mark_lost_list(dir: &DataDir, list: &Profiles) -> Result<(), StoreError> {
    let path = dir.profile_list();
    if path.exists() || kept_aside(&path)?.is_some() {
        return Ok(());
    }
    let known = list.profiles.iter().filter_map(Listed::known);
    let known: Vec<Guid> = known.map(|profile| profile.guid).collect();
    let items = entries(&dir.profiles())?;
    if items.iter().any(|path| orphan(path, &known)) {
        replace(&aside_name(&path), b"")?;
    }
    Ok(())
}

impl Store {
    /// Moves to the trash the display items and assets of profiles that `profiles.xml`
    /// no longer holds, and the assets no item of a listed profile mentions. To be
    /// called after saving the list, and when nothing unsaved is left.
    pub fn prune(&self) -> Result<Prune, StoreError> {
        let listed = match listed(&self.dir().profile_list())? {
            Ok(listed) => listed,
            Err(why) => return Ok(Prune::Skipped(why)),
        };
        let trash = Trash::new(self.dir().root());
        let mut report = PruneReport::default();
        let items = entries(&self.dir().profiles())?.into_iter();
        for path in items.filter(|path| path.is_file() && orphan(path, &listed)) {
            trash.take(&path, &mut report);
        }
        let assets = entries(&self.dir().assets_root())?.into_iter();
        for path in assets.filter(|path| path.is_dir() && orphan(path, &listed)) {
            trash.take(&path, &mut report);
        }
        for guid in &listed {
            unused_assets(self.dir(), guid, &trash, &mut report)?;
        }
        Ok(Prune::Done(report))
    }
}
