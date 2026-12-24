//! What the profiles page does to the list and to the files. A change to the list is
//! saved before the state takes it, so that a failed write leaves both as they were.

mod transfer;

use std::time::SystemTime;

use ip_model::{DisplayItems, Guid, Listed, Profile};
use ip_store::{Loaded, StoreError, new_guid};

use crate::text::{dialogs, profiles as text};
use crate::{AppState, Change, UiError, Warning};

/// The longest name the profiles page accepts.
pub(crate) const NAME_LIMIT: usize = 25;

/// The name of the duplicate of `name`, cut so that the whole fits [`NAME_LIMIT`].
fn copy_name(name: &str) -> String {
    let room = NAME_LIMIT - text::COPY_SUFFIX.chars().count();
    let start: String = name.chars().take(room).collect();
    format!("{start}{}", text::COPY_SUFFIX)
}

impl AppState {
    fn existing(&self, guid: Guid) -> Result<&Profile, UiError> {
        self.profile(&guid).ok_or(UiError::NoSuchProfile)
    }

    /// Saves the list after `edit`, then takes it.
    fn commit(&mut self, edit: impl FnOnce(&mut Vec<Listed<Profile>>)) -> Result<(), UiError> {
        let mut list = self.profiles.clone();
        edit(&mut list.profiles);
        self.store.save_profiles(&list)?;
        self.profiles = list;
        self.record(Change::ProfileList);
        Ok(())
    }

    /// Adds an empty profile with `font` as its default, saves and selects it
    /// (`ProfilesPage.xaml.cs:54-65`).
    pub fn create_profile(&mut self, font: &str) -> Result<Guid, UiError> {
        let profile = Profile {
            guid: new_guid()?,
            name: text::new_name(self.known_profiles().count() + 1),
            font: font.to_owned(),
            ..Profile::default()
        };
        let guid = profile.guid;
        self.store.save_items(&guid, &DisplayItems::default())?;
        self.commit(|list| list.push(Listed::Known(profile)))?;
        self.selected = Some(guid);
        Ok(guid)
    }

    /// The items of a profile as the user sees them: those of its session, else those
    /// of its file.
    fn current_items(&mut self, guid: Guid) -> Result<DisplayItems, UiError> {
        if let Some(session) = self.sessions.get(&guid) {
            return Ok(DisplayItems {
                items: session.items().to_vec(),
                ..DisplayItems::default()
            });
        }
        let loaded = self.store.load_items(&guid)?;
        if let Some(warning) = Warning::from_loaded(dialogs::ITEMS_FILE, &loaded) {
            self.warn(warning);
        }
        match loaded {
            Loaded::Damaged { aside, .. } => Err(StoreError::DamagedItems(aside).into()),
            other => Ok(other.value().unwrap_or_default()),
        }
    }

    /// Makes a copy of a profile, its items and its assets, saves and selects it.
    pub fn duplicate_profile(&mut self, source: Guid) -> Result<Guid, UiError> {
        let mut copy = self.existing(source)?.clone();
        copy.guid = new_guid()?;
        copy.name = copy_name(&copy.name);
        copy.is_selected = false;
        let guid = copy.guid;
        let items = self.current_items(source)?;
        self.store.copy_assets(&source, &guid)?;
        self.store.save_items(&guid, &items)?;
        self.commit(|list| list.push(Listed::Known(copy)))?;
        self.selected = Some(guid);
        Ok(guid)
    }

    /// Removes a profile, never the last one. Its files are left to the cleanup of the
    /// program.
    pub fn delete_profile(&mut self, guid: Guid) -> Result<(), UiError> {
        self.existing(guid)?;
        if self.known_profiles().count() <= 1 {
            return Err(UiError::LastProfile);
        }
        let keep = |listed: &Listed<Profile>| listed.known().is_none_or(|p| p.guid != guid);
        self.settle_autosave();
        self.commit(|list| list.retain(keep))?;
        self.sessions.remove(&guid);
        self.previews.remove(&guid);
        self.selected = self.default_selection();
        Ok(())
    }

    /// Switches a profile on or off and saves the list at once.
    pub fn set_profile_active(&mut self, guid: Guid, active: bool) -> Result<(), UiError> {
        self.existing(guid)?;
        self.commit(|list| {
            for listed in list {
                if let Listed::Known(profile) = listed
                    && profile.guid == guid
                {
                    profile.active = active;
                }
            }
        })
    }

    /// The "Save" button: the list, and the items if the profile is being edited.
    pub fn save_profile(&mut self, guid: Guid) -> Result<(), UiError> {
        self.existing(guid)?;
        self.settle_autosave();
        match self.sessions.get_mut(&guid) {
            Some(session) => session.save(&self.store, &self.profiles)?,
            None => self.store.save_profiles(&self.profiles)?,
        }
        self.note_saved(guid, SystemTime::now(), false);
        self.record(Change::ProfileList);
        Ok(())
    }

    /// The "Revert" button: the properties of the profile as last saved. False if the
    /// saved list does not hold it.
    pub fn revert_profile(&mut self, guid: Guid) -> Result<bool, UiError> {
        let loaded = self.store.load_profiles()?;
        if let Some(warning) = Warning::from_loaded(dialogs::LIST_FILE, &loaded) {
            self.warn(warning);
        }
        let saved = loaded.value().and_then(|list| {
            let mut known = list.profiles.into_iter().filter_map(|listed| match listed {
                Listed::Known(profile) => Some(profile),
                Listed::Opaque(_) => None,
            });
            known.find(|profile| profile.guid == guid)
        });
        let Some(mut saved) = saved else {
            return Ok(false);
        };
        saved.normalize();
        if let Some(session) = self.sessions.get_mut(&guid) {
            session.set_profile(saved.clone());
        }
        *self.profile_mut(&guid).ok_or(UiError::NoSuchProfile)? = saved;
        self.record(Change::ProfileList);
        Ok(true)
    }
}
