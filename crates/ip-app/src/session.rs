//! The overlay windows while the program runs: those the profiles ask for are opened,
//! changed and closed as the list changes (CFG-29). It lives on the interface thread;
//! the windows have a thread of their own.

mod events;
mod grip;

use std::collections::{HashMap, HashSet};
use std::time::Duration;

use ip_editor::same_value;
use ip_model::{Guid, Profile};
use ip_overlay::{OverlayEvent, Overlays};
use ip_render::SharedFrames;

use crate::fps::{Meters, ProfileSource, Rate};
use crate::logging::Log;
use crate::scenes::Scenes;
pub use events::Event;
pub(crate) use events::Forward;
pub(crate) use grip::{Grip, Held};

const SOURCE: &str = "session";

/// What a window reads its pictures from.
#[derive(Clone)]
pub(crate) struct Feed {
    pub(crate) frames: SharedFrames,
    pub(crate) scenes: Scenes,
    pub(crate) meters: Meters,
    pub(crate) rate: Rate,
}

/// The overlay windows.
pub(crate) struct Windows {
    overlays: Overlays,
    feed: Feed,
    log: Log,
    /// The windows there are, each with the profile it was last given.
    open: HashMap<Guid, Profile>,
    /// Closed by the user: not opened again until asked.
    dismissed: HashSet<Guid>,
}

impl Windows {
    pub(crate) fn new(overlays: Overlays, feed: Feed, log: Log) -> Self {
        Self {
            overlays,
            feed,
            log,
            open: HashMap::new(),
            dismissed: HashSet::new(),
        }
    }

    fn open_one(&mut self, profile: &Profile) {
        let guid = profile.guid;
        let feed = &self.feed;
        let subscription = feed.frames.subscribe_window(guid, feed.rate.get());
        let source = ProfileSource::new(
            guid,
            subscription,
            feed.scenes.clone(),
            feed.meters.clone(),
            feed.rate.clone(),
        );
        let name = &profile.name;
        match self.overlays.open(profile.clone(), Box::new(source)) {
            Ok(()) => self.log.info(SOURCE, &format!("showing {name:?}")),
            Err(error) => {
                let why = format!("window of {name:?}: {error}");
                self.log.error(SOURCE, &why);
            }
        }
        // Remembered also when it failed: it is not tried again at every round.
        self.open.insert(guid, profile.clone());
    }

    fn close_one(&mut self, profile: Guid) {
        self.open.remove(&profile);
        if let Err(error) = self.overlays.close(profile) {
            self.log.warning(SOURCE, &error.to_string());
        }
    }

    /// Makes the windows those of `wanted`, as these profiles are now.
    pub(crate) fn sync(&mut self, wanted: &[Profile]) {
        let asked: HashSet<Guid> = wanted.iter().map(|profile| profile.guid).collect();
        // A profile switched off and on again gets its window back.
        self.dismissed.retain(|profile| asked.contains(profile));
        let gone = self.open.keys().filter(|open| !asked.contains(open));
        for profile in gone.copied().collect::<Vec<_>>() {
            self.close_one(profile);
        }
        for profile in wanted {
            let guid = profile.guid;
            if self.dismissed.contains(&guid) {
                continue;
            }
            match self.open.get(&guid) {
                None => self.open_one(profile),
                Some(shown) if !same_value(shown, profile) => {
                    if let Err(error) = self.overlays.update(profile.clone()) {
                        self.log.warning(SOURCE, &error.to_string());
                    }
                    self.open.insert(guid, profile.clone());
                }
                Some(_) => {}
            }
        }
    }

    /// The window says the user moved or resized it: it has this profile already.
    pub(crate) fn placed(&mut self, profile: &Profile) {
        if let Some(shown) = self.open.get_mut(&profile.guid) {
            shown.clone_from(profile);
        }
    }

    /// What a window says that changes nothing in the profile.
    pub(crate) fn heard(&mut self, profile: Guid, name: &str, event: &OverlayEvent) {
        match event {
            OverlayEvent::Closed => {
                let said = format!("the window of {name} was closed");
                self.log.info(SOURCE, &said);
                self.open.remove(&profile);
                self.dismissed.insert(profile);
            }
            OverlayEvent::Failed(why) => {
                self.log.error(SOURCE, &format!("window of {name}: {why}"));
            }
            OverlayEvent::Hidden => {
                let why = "its monitor is not connected";
                self.log.info(SOURCE, &format!("{name} waits: {why}"));
            }
            _ => {}
        }
    }

    /// Forgets what is open and what was closed, so that the next
    /// [`sync`](Windows::sync) shows every window again, or brings it forward.
    pub(crate) fn reopen(&mut self) {
        self.open.clear();
        self.dismissed.clear();
    }

    /// Whether this profile has its window.
    pub(crate) fn shows(&self, profile: Guid) -> bool {
        self.open.contains_key(&profile)
    }

    /// Whether some window is open.
    pub(crate) fn any(&self) -> bool {
        !self.open.is_empty()
    }

    /// Whether the window thread answers within `limit`.
    pub(crate) fn answers(&self, limit: Duration) -> bool {
        self.overlays.answers(limit)
    }

    /// Closes the windows and ends their thread.
    pub(crate) fn shutdown(self) {
        if let Err(error) = self.overlays.shutdown() {
            self.log.warning(SOURCE, &error.to_string());
        }
    }
}
