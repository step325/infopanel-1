//! The migrations that touch files: version 114 kept the absolute paths of the images.

use std::path::{Path, PathBuf};

use ip_model::{DisplayItem, Guid, ImageProperties, Settings, read_display_items};
use ip_paths::is_remote_or_device;

use crate::assets::add_file;
use crate::atomic::read_optional;
use crate::guard::no_link_anywhere;
use crate::prune::entries;
use crate::{DataDir, Store, StoreError, migrate_settings};

/// The last version that kept absolute paths.
const ABSOLUTE_PATHS: i32 = 114;

/// What [`Store::upgrade`] did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Upgrade {
    /// The settings changed, and have been saved.
    pub changed: bool,
    /// Items files that cannot be read, left as they are.
    pub unread: Vec<PathBuf>,
    /// Images that could not be copied; their items still hold the old path.
    pub missing_images: Vec<PathBuf>,
    /// How many of those were refused rather than not found or not read: neither an
    /// image nor a video, on a server or a device, or, in the strict mode, reached
    /// through a link or by a path that is not plain and absolute.
    pub skipped: usize,
}

/// Where the images of one profile are taken in.
struct Intake<'a> {
    dir: &'a DataDir,
    assets: PathBuf,
    done: &'a mut Upgrade,
}

impl Intake<'_> {
    /// Makes this image a file of the assets, if it is named by an absolute path.
    fn take(&mut self, image: &mut ImageProperties) -> Result<bool, StoreError> {
        // An empty path names no image: there is nothing to copy, and nothing is missing.
        let path = image.file_path.as_ref().filter(|path| !path.is_empty());
        let path = path.map(PathBuf::from);
        let Some(path) = path.filter(|_| !image.relative_path) else {
            return Ok(false);
        };
        // Opening a server logs in to it by itself: refused before the disk is asked, in
        // either mode. And the profile may have been written by who cannot read what it
        // names.
        let remote = image.file_path.as_deref().is_some_and(is_remote_or_device);
        if remote || (self.dir.is_strict() && no_link_anywhere(&path).is_err()) {
            self.done.skipped += 1;
            self.done.missing_images.push(path);
            return Ok(false);
        }
        match add_file(self.dir, &self.assets, &path) {
            Ok(name) => {
                image.file_path = Some(name);
                image.relative_path = true;
                Ok(true)
            }
            // The assets themselves lead elsewhere: the upgrade stops, to be done again.
            Err(refused @ StoreError::LinkInTheWay(_)) => Err(refused),
            Err(error) => {
                let refused =
                    matches!(error, StoreError::NotAnImage(_) | StoreError::UnsafeName(_));
                self.done.skipped += usize::from(refused);
                self.done.missing_images.push(path);
                Ok(false)
            }
        }
    }

    /// [`Intake::take`] on every image, groups included; says whether any changed.
    fn relativize(&mut self, items: &mut [DisplayItem]) -> Result<bool, StoreError> {
        let mut changed = false;
        for item in items {
            changed |= match item {
                DisplayItem::Group(group) => self.relativize(&mut group.items)?,
                DisplayItem::Image(it) => self.take(&mut it.image)?,
                _ => false,
            };
        }
        Ok(changed)
    }
}

/// The profile an items file belongs to.
fn profile_of(path: &Path) -> Option<Guid> {
    let extension = path.extension().filter(|found| *found == "xml");
    extension.and(path.file_stem()?.to_str()?.parse().ok())
}

impl Store {
    fn upgrade_items(&self, done: &mut Upgrade) -> Result<(), StoreError> {
        let profiles = self.dir().profiles();
        // Not even listed through a link.
        self.dir().check_no_link(&profiles)?;
        for path in entries(&profiles)? {
            let Some(profile) = profile_of(&path) else {
                continue;
            };
            let Some(bytes) = read_optional(&path)? else {
                continue;
            };
            let Ok(mut list) = read_display_items(&bytes) else {
                done.unread.push(path);
                continue;
            };
            let mut intake = Intake {
                dir: self.dir(),
                assets: self.dir().assets(&profile),
                done,
            };
            if intake.relativize(&mut list.items)? {
                self.save_items(&profile, &list)?;
            }
        }
        Ok(())
    }

    /// Migrates the settings just loaded from disk, with the files their version asks
    /// for, and saves them if they changed. Not for settings made up because the file
    /// is missing or damaged: see [`crate::fresh_settings`].
    pub fn upgrade(&self, settings: &mut Settings) -> Result<Upgrade, StoreError> {
        let mut done = Upgrade::default();
        if settings.version == ABSOLUTE_PATHS {
            self.upgrade_items(&mut done)?;
        }
        done.changed = migrate_settings(settings);
        if done.changed {
            self.save_settings(settings)?;
        }
        Ok(done)
    }
}
