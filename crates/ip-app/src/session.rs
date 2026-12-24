//! The program while it runs: its windows, what happens to them and the saving of what
//! the user moves. It lives on the main thread.

mod events;

use std::collections::HashSet;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use ip_model::{Guid, Listed, Profile, Profiles};
use ip_overlay::{OverlayEvent, Overlays, Placed};
use ip_render::SharedFrames;
use ip_store::Store;

use crate::AppError;
use crate::drawing::ProfileSource;
use crate::logging::Log;
use crate::scenes::Scenes;
pub use events::Event;
pub(crate) use events::Forward;

const SOURCE: &str = "session";
/// From the last change to the save (`ConfigModel`, `PIANO.md`).
const SAVE_DELAY: Duration = Duration::from_millis(500);
/// The longest wait between two tries of a save that fails.
const RETRY_LIMIT: Duration = Duration::from_secs(60);
/// For the window thread to answer before a second start is told of the windows.
const WINDOWS_WAIT: Duration = Duration::from_secs(3);

/// The windows and the profiles.
pub(crate) struct Session {
    pub(crate) store: Store,
    pub(crate) profiles: Profiles,
    pub(crate) scenes: Scenes,
    pub(crate) frames: SharedFrames,
    pub(crate) overlays: Overlays,
    pub(crate) frame_rate: u32,
    pub(crate) log: Log,
    /// The profiles with a window.
    pub(crate) open: HashSet<Guid>,
    /// When the profiles are to be saved.
    pub(crate) save_at: Option<Instant>,
    /// The wait before the latest try of a save that failed; zero after one that did
    /// not.
    pub(crate) retry_in: Duration,
}

impl Session {
    /// Opens the window of every profile that has a scene, or brings it forward.
    pub(crate) fn show_active(&mut self) -> Result<(), AppError> {
        let known = self.profiles.profiles.iter().filter_map(Listed::known);
        for profile in known.filter(|profile| self.scenes.get(profile.guid).is_some()) {
            let subscription = self.frames.subscribe(profile.guid, self.frame_rate);
            let source = Box::new(ProfileSource(subscription));
            self.overlays.open(profile.clone(), source)?;
            self.open.insert(profile.guid);
            self.log
                .info(SOURCE, &format!("showing {:?}", profile.name));
        }
        Ok(())
    }

    fn change(&mut self, id: Guid, change: impl FnOnce(&mut Profile)) {
        let mut known = self.profiles.profiles.iter_mut();
        let found = known.find_map(|listed| match listed {
            Listed::Known(profile) if profile.guid == id => Some(profile),
            _ => None,
        });
        let Some(profile) = found else {
            return;
        };
        change(profile);
        self.scenes.change_profile(profile);
        self.save_at = Some(Instant::now() + SAVE_DELAY);
    }

    fn name(&self, id: Guid) -> String {
        let mut known = self.profiles.profiles.iter().filter_map(Listed::known);
        let found = known.find(|profile| profile.guid == id);
        found.map_or_else(|| id.to_string(), |profile| format!("{:?}", profile.name))
    }

    /// `false` when no window is left.
    fn window(&mut self, id: Guid, event: OverlayEvent) -> bool {
        let name = self.name(id);
        match event {
            OverlayEvent::Moved(Placed {
                target_window,
                window_x,
                window_y,
            }) => self.change(id, |profile| {
                profile.target_window = target_window;
                (profile.window_x, profile.window_y) = (window_x, window_y);
            }),
            OverlayEvent::Resized { width, height } => self.change(id, |profile| {
                (profile.width, profile.height) = (width, height);
            }),
            OverlayEvent::Closed => {
                self.log
                    .info(SOURCE, &format!("the window of {name} was closed"));
                self.open.remove(&id);
                return !self.open.is_empty();
            }
            OverlayEvent::Failed(why) => {
                self.log.error(SOURCE, &format!("window of {name}: {why}"));
            }
            OverlayEvent::Hidden => {
                let why = "its monitor is not connected";
                self.log.info(SOURCE, &format!("{name} waits: {why}"));
            }
            OverlayEvent::Shown | OverlayEvent::Pointer(_) | OverlayEvent::Key(_) => {}
        }
        true
    }

    /// Writes the profiles if something changed. A save that fails is tried again,
    /// later each time, and once more at the end.
    fn save(&mut self) {
        if self.save_at.is_none() {
            return;
        }
        match self.store.save_profiles(&self.profiles) {
            Ok(()) => (self.save_at, self.retry_in) = (None, Duration::ZERO),
            Err(error) => {
                self.retry_in = (self.retry_in * 2).clamp(SAVE_DELAY * 2, RETRY_LIMIT);
                self.save_at = Some(Instant::now() + self.retry_in);
                self.log
                    .error(SOURCE, &format!("profiles not saved: {error}"));
            }
        }
    }

    fn next(&mut self, events: &Receiver<Event>) -> Option<Event> {
        loop {
            let Some(at) = self.save_at else {
                return events.recv().ok();
            };
            match events.recv_timeout(at.saturating_duration_since(Instant::now())) {
                Ok(event) => return Some(event),
                Err(RecvTimeoutError::Timeout) => self.save(),
                Err(RecvTimeoutError::Disconnected) => return None,
            }
        }
    }

    /// Runs until asked to end or the last window is closed.
    pub(crate) fn serve(&mut self, events: &Receiver<Event>) -> Result<(), AppError> {
        while let Some(event) = self.next(events) {
            match event {
                Event::Quit => break,
                Event::Show(shown) => {
                    self.show_active()?;
                    // Only windows that can come are said to have been shown.
                    if self.overlays.answers(WINDOWS_WAIT) {
                        // The request may have been given up meanwhile.
                        let _ = shown.send(());
                    }
                }
                Event::Overlay { profile, event } => {
                    if !self.window(profile, event) {
                        break;
                    }
                }
            }
        }
        Ok(())
    }

    /// Closes the windows and saves what is left to save.
    pub(crate) fn finish(mut self) {
        self.save();
        if let Err(error) = self.overlays.shutdown() {
            self.log.warning(SOURCE, &error.to_string());
        }
    }
}
