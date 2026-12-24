//! One round of the program, between two frames: what the other threads said is heard,
//! the screen is served and what is due is saved.

use std::time::{Duration, Instant};

use ip_model::Guid;
use ip_overlay::OverlayEvent;
use ip_store::Loaded;
use ip_ui::{AppState, Waker};

use super::places::Placing;
use super::{Program, SOURCE};
use crate::rebind_imported;
use crate::session::Event;

/// For the window thread to answer before a second start is told of the windows.
const WINDOWS_WAIT: Duration = Duration::from_secs(3);
/// The program looks around at least this often.
const IDLE: Duration = Duration::from_millis(250);

impl Program {
    pub(super) fn round(&mut self, state: &mut AppState) {
        if self.finished {
            return;
        }
        let now = Instant::now();
        self.ready_to_edit(state);
        self.hear(state);
        self.answers(state);
        self.rebind(state);
        self.read_sensors(state, now);
        self.after_editing(state);
        self.run_panels(state, now);
        self.run_plugins(state, now);
        self.run_web(state);
        self.run_hotkeys(state);
        self.sync(state);
        self.warn_of_the_reads(state);
        self.exchange(state);
        self.save_due(state, now);
        state.overlays_shown = self.windows.as_ref().is_some_and(|windows| windows.any());
    }

    /// Asks for the next round: at once for a save that is due sooner than usual.
    pub(super) fn wake_later(&self, waker: &Waker) {
        let now = Instant::now();
        let saves = [&self.settings_save, &self.places.due];
        let due = saves.iter().filter_map(|save| save.wait(now));
        waker.wake_after(due.min().map_or(IDLE, |wait| wait.min(IDLE)));
    }

    fn hear(&mut self, state: &mut AppState) {
        let Some(inbox) = &self.inbox else {
            return;
        };
        for event in inbox.try_iter().collect::<Vec<_>>() {
            match event {
                Event::Quit => state.exit(),
                Event::System { event, done } => self.heard_system(state, event, done),
                Event::Show(shown) => {
                    if let Some(windows) = &mut self.windows {
                        windows.reopen();
                    }
                    self.sync(state);
                    state.show_window();
                    let windows = self.windows.as_ref();
                    // Only windows that can come are said to have been shown.
                    if windows.is_none_or(|windows| windows.answers(WINDOWS_WAIT)) {
                        // The request may have been given up meanwhile.
                        let _ = shown.send(());
                    }
                }
                Event::Overlay {
                    profile,
                    event,
                    held,
                } => self.overlay(state, profile, &event, held),
            }
        }
        if self.keyboard.quit_asked() {
            state.exit();
        }
    }

    fn overlay(&mut self, state: &mut AppState, id: Guid, event: &OverlayEvent, held: bool) {
        match event {
            OverlayEvent::Pointer(pointer) => self.pointer(state, id, pointer, held),
            OverlayEvent::Key(key) => self.editing.key(state, *key),
            OverlayEvent::Moved(placed) => self.moved(state, id, Placing::At(placed.clone())),
            &OverlayEvent::Resized { width, height } => {
                self.moved(state, id, Placing::Sized { width, height });
            }
            other => {
                let mut known = state.known_profiles();
                let found = known.find(|profile| profile.guid == id);
                let name =
                    found.map_or_else(|| id.to_string(), |profile| format!("{:?}", profile.name));
                if let Some(windows) = &mut self.windows {
                    windows.heard(id, &name, other);
                }
            }
        }
    }

    /// The user moved or resized a window: the profile takes it and its place is saved
    /// half a second later.
    fn moved(&mut self, state: &mut AppState, id: Guid, placing: Placing) {
        let found = state.known_profiles().find(|profile| profile.guid == id);
        let Some(mut profile) = found.cloned() else {
            return;
        };
        placing.apply(&mut profile);
        if let Some(windows) = &mut self.windows {
            windows.placed(&profile);
        }
        state.apply_profile(profile);
        self.places.add(id, placing, Instant::now());
    }

    /// Binds the HWiNFO sensors of the imported profiles to those of this computer, once
    /// its readings are there (CFG-50).
    fn rebind(&mut self, state: &mut AppState) {
        let readings = self.sensors.snapshot();
        if self.imported.is_empty() || !readings.hwinfo_available() {
            return;
        }
        for id in std::mem::take(&mut self.imported) {
            let fixed = if let Some(session) = state.sessions.get_mut(&id) {
                let untouched = !session.is_dirty();
                let fixed = session
                    .correct(|item| rebind_imported(std::slice::from_mut(item), &readings) > 0);
                // As the original saves what it has just imported; elements the user is
                // changing are left to the "Save" button. The list of profiles, which
                // the import wrote, is not touched.
                let save = (fixed > 0 && untouched)
                    .then(|| session.save_items(&state.store).map_err(|e| e.to_string()));
                save.unwrap_or(Ok(())).map(|()| fixed)
            } else {
                let loaded = state.store.load_items(&id);
                let list = loaded.map(Loaded::value).map_err(|e| e.to_string());
                list.and_then(|list| {
                    let mut list = list.unwrap_or_default();
                    let fixed = rebind_imported(&mut list.items, &readings);
                    if fixed > 0 {
                        state
                            .store
                            .save_items(&id, &list)
                            .map_err(|e| e.to_string())?;
                    }
                    Ok(fixed)
                })
            };
            self.publisher.forget(id);
            match fixed {
                Ok(fixed) => {
                    let said = format!("{fixed} sensors of an imported profile bound again");
                    self.log.info(SOURCE, &said);
                }
                Err(why) => self.failed(state, "Sensors not bound again", &why),
            }
        }
    }
}
