//! Where the user put the overlay windows (CFG-29). A drag is written into the list of
//! profiles as it was last saved: the one in memory also holds what the pages have not
//! confirmed, which only "Save" writes. It is written whole only when neither the saved
//! one nor its backup can be read.

use std::mem::discriminant;
use std::time::Instant;

use ip_model::{Guid, Listed, Profile, Profiles};
use ip_overlay::Placed;
use ip_store::{Loaded, Store, StoreError};
use ip_ui::{LIST_FILE, Warning};

use crate::saving::Debounce;

/// What the user did to a window.
#[derive(Debug, Clone)]
pub(super) enum Placing {
    /// Moved there.
    At(Placed),
    /// Resized to this.
    Sized { width: i32, height: i32 },
}

impl Placing {
    /// Puts it in the profile; nothing else of it changes.
    pub(super) fn apply(&self, profile: &mut Profile) {
        match self {
            Self::At(placed) => {
                profile.target_window.clone_from(&placed.target_window);
                (profile.window_x, profile.window_y) = (placed.window_x, placed.window_y);
            }
            &Self::Sized { width, height } => (profile.width, profile.height) = (width, height),
        }
    }

    /// Whether the window of the profile is still where, or as large as, this says.
    fn holds(&self, profile: &Profile) -> bool {
        match self {
            Self::At(placed) => {
                let at = (profile.window_x, profile.window_y);
                profile.target_window == placed.target_window
                    && at == (placed.window_x, placed.window_y)
            }
            &Self::Sized { width, height } => (profile.width, profile.height) == (width, height),
        }
    }
}

/// What is not written yet: the last of each kind for each profile.
#[derive(Default)]
pub(super) struct Places {
    waiting: Vec<(Guid, Placing)>,
    /// When to write them.
    pub(super) due: Debounce,
}

impl Places {
    /// The window of `profile` was moved or resized at `now`.
    pub(super) fn add(&mut self, profile: Guid, placing: Placing, now: Instant) {
        let kind = discriminant(&placing);
        self.waiting
            .retain(|(of, before)| *of != profile || discriminant(before) != kind);
        self.waiting.push((profile, placing));
        self.due.touch(now);
    }

    /// Writes them into the saved list. A place its profile in `current`, the list the
    /// program holds, has since left is dropped: the user has saved, reverted or typed
    /// another one. A damaged list is that of its backup where there is one, else it is
    /// written again from `current`; gives what the user is then to be told.
    pub(super) fn write(
        &mut self,
        store: &Store,
        current: &Profiles,
    ) -> Result<Option<Warning>, StoreError> {
        self.waiting.retain(|(of, placing)| {
            let mut known = current.profiles.iter().filter_map(Listed::known);
            let found = known.find(|profile| profile.guid == *of);
            found.is_some_and(|profile| placing.holds(profile))
        });
        let loaded = store.load_profiles()?;
        let warning = Warning::from_loaded(LIST_FILE, &loaded);
        match loaded {
            Loaded::Read(mut list)
            | Loaded::Restored {
                value: mut list, ..
            } => {
                self.put(&mut list);
                store.save_profiles(&list)?;
            }
            _ => store.save_profiles(current)?,
        }
        self.waiting.clear();
        self.due.saved();
        Ok(warning)
    }

    /// Puts what waits into the profiles of `list`.
    fn put(&self, list: &mut Profiles) {
        for listed in &mut list.profiles {
            let Listed::Known(profile) = listed else {
                continue;
            };
            let guid = profile.guid;
            let of_it = self.waiting.iter().filter(|(of, _)| *of == guid);
            of_it.for_each(|(_, placing)| placing.apply(profile));
        }
    }
}
