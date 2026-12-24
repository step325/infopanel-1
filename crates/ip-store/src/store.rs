//! Settings, list of profiles and display items.

use std::fs;
use std::path::Path;
use std::time::SystemTime;

use ip_model::{
    DisplayItems, Guid, Profiles, Settings, read_display_items, read_profiles, read_settings,
    write_display_items, write_profiles, write_settings,
};

use crate::aside::set_aside;
use crate::atomic::{replace, save};
use crate::load::{load, peek};
use crate::prune::mark_lost_list;
use crate::{Damage, DataDir, Loaded, Peeked, StoreError};

fn settings(bytes: &[u8]) -> Result<Settings, Damage> {
    read_settings(bytes).map_err(Damage::Unreadable)
}

fn profile_list(bytes: &[u8]) -> Result<Profiles, Damage> {
    let list = read_profiles(bytes).map_err(Damage::Unreadable)?;
    if list.profiles.is_empty() {
        return Err(Damage::NoProfiles);
    }
    Ok(list)
}

fn items(bytes: &[u8]) -> Result<DisplayItems, Damage> {
    read_display_items(bytes).map_err(Damage::Unreadable)
}

/// Saves, unless the present file is damaged: it is then set aside first, so that it
/// does not take the place of a good backup.
pub(crate) fn save_over<T>(
    dir: &DataDir,
    path: &Path,
    bytes: &[u8],
    parse: impl Fn(&[u8]) -> Result<T, Damage>,
) -> Result<(), StoreError> {
    // Before the present content is read, which would be copied into the backup.
    dir.prepare_write(path)?;
    if dir
        .read(path)?
        .is_some_and(|present| parse(&present).is_err())
    {
        set_aside(dir, path)?;
    }
    save(dir, path, bytes)
}

/// The files of a data folder. Reading is faithful: the `normalize` methods of the
/// model are left to whoever shows or edits.
#[derive(Debug, Clone)]
pub struct Store {
    dir: DataDir,
}

impl Store {
    /// The store over a data folder.
    pub fn new(dir: DataDir) -> Self {
        Self { dir }
    }

    /// Where the files are.
    pub fn dir(&self) -> &DataDir {
        &self.dir
    }

    /// Reads `settings.xml`.
    pub fn load_settings(&self) -> Result<Loaded<Settings>, StoreError> {
        load(&self.dir, &self.dir.settings(), settings)
    }

    /// Reads `settings.xml`, moving nothing.
    pub fn peek_settings(&self) -> Result<Peeked<Settings>, StoreError> {
        peek(&self.dir, &self.dir.settings(), settings)
    }

    /// Writes `settings.xml`.
    pub fn save_settings(&self, value: &Settings) -> Result<(), StoreError> {
        save_over(
            &self.dir,
            &self.dir.settings(),
            &write_settings(value),
            settings,
        )
    }

    /// Reads `profiles.xml`.
    pub fn load_profiles(&self) -> Result<Loaded<Profiles>, StoreError> {
        load(&self.dir, &self.dir.profile_list(), profile_list)
    }

    /// Reads `profiles.xml`, moving nothing.
    pub fn peek_profiles(&self) -> Result<Peeked<Profiles>, StoreError> {
        peek(&self.dir, &self.dir.profile_list(), profile_list)
    }

    /// Writes `profiles.xml`. No other file is touched: see [`Store::prune`].
    pub fn save_profiles(&self, list: &Profiles) -> Result<(), StoreError> {
        if list.profiles.is_empty() {
            return Err(StoreError::NoProfiles);
        }
        mark_lost_list(&self.dir, list)?;
        let bytes = write_profiles(list);
        save_over(&self.dir, &self.dir.profile_list(), &bytes, profile_list)
    }

    /// Reads the display items of a profile.
    pub fn load_items(&self, profile: &Guid) -> Result<Loaded<DisplayItems>, StoreError> {
        load(&self.dir, &self.dir.items(profile), items)
    }

    /// Reads the display items of a profile, moving nothing.
    pub fn peek_items(&self, profile: &Guid) -> Result<Peeked<DisplayItems>, StoreError> {
        peek(&self.dir, &self.dir.items(profile), items)
    }

    /// When the file of the items of a profile was last written; `None` when there is
    /// none, when it is a link the program does not follow, or when it cannot be told.
    pub fn items_modified(&self, profile: &Guid) -> Option<SystemTime> {
        let path = self.dir.items(profile);
        self.dir.check_no_link(&path).ok()?;
        fs::symlink_metadata(path).ok()?.modified().ok()
    }

    /// Writes the display items of a profile.
    pub fn save_items(&self, profile: &Guid, list: &DisplayItems) -> Result<(), StoreError> {
        let bytes = write_display_items(list);
        save_over(&self.dir, &self.dir.items(profile), &bytes, items)
    }

    /// The bytes of `plugins.bin`, none when there is no file.
    pub fn load_plugin_states(&self) -> Result<Vec<u8>, StoreError> {
        let found = self.dir.read(&self.dir.plugin_states())?;
        Ok(found.unwrap_or_default())
    }

    /// Replaces `plugins.bin` with these bytes. The one way the program has to write it:
    /// a write of its own would not be behind the rule about links.
    pub fn save_plugin_states(&self, bytes: &[u8]) -> Result<(), StoreError> {
        replace(&self.dir, &self.dir.plugin_states(), bytes)
    }
}
