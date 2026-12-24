//! The migrations that touch files: version 114 kept the absolute paths of the images.

use std::path::{Path, PathBuf};

use ip_model::{DisplayItem, Guid, ImageProperties, Settings, read_display_items};

use crate::assets::add_file;
use crate::atomic::read_optional;
use crate::prune::entries;
use crate::{Store, StoreError, migrate_settings};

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
}

/// Makes this image a file of `assets`, if it is named by an absolute path.
fn take_in(image: &mut ImageProperties, assets: &Path, missing: &mut Vec<PathBuf>) -> bool {
    // An empty path names no image: there is nothing to copy, and nothing is missing.
    let path = image.file_path.as_ref().filter(|path| !path.is_empty());
    let path = path.map(PathBuf::from);
    let Some(path) = path.filter(|_| !image.relative_path) else {
        return false;
    };
    match add_file(assets, &path) {
        Ok(name) => {
            image.file_path = Some(name);
            image.relative_path = true;
            true
        }
        Err(_) => {
            missing.push(path);
            false
        }
    }
}

/// [`take_in`] on every image, groups included; says whether any changed.
fn relativize(items: &mut [DisplayItem], assets: &Path, missing: &mut Vec<PathBuf>) -> bool {
    let mut changed = false;
    for item in items {
        changed |= match item {
            DisplayItem::Group(group) => relativize(&mut group.items, assets, missing),
            DisplayItem::Image(it) => take_in(&mut it.image, assets, missing),
            _ => false,
        };
    }
    changed
}

/// The profile an items file belongs to.
fn profile_of(path: &Path) -> Option<Guid> {
    let extension = path.extension().filter(|found| *found == "xml");
    extension.and(path.file_stem()?.to_str()?.parse().ok())
}

impl Store {
    fn upgrade_items(&self, done: &mut Upgrade) -> Result<(), StoreError> {
        for path in entries(&self.dir().profiles())? {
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
            let assets = self.dir().assets(&profile);
            if relativize(&mut list.items, &assets, &mut done.missing_images) {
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
