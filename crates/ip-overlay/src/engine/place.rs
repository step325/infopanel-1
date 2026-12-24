//! Where each window goes: the monitors, and the changes of the profiles.

use ip_model::{Guid, Profile};
use ip_platform::{Placement, Rect, place};

use super::Engine;
use crate::window::{Presence, placed_anew, side};
use crate::{Desktop, OverlayEvent};

impl<D: Desktop> Engine<D> {
    /// Lists the monitors again. When they cannot be had the last list stays, and the
    /// reason is given back.
    pub(super) fn list_monitors(&mut self) -> Option<String> {
        match self.desktop.monitors() {
            Ok(monitors) => {
                self.monitors = monitors;
                None
            }
            Err(error) => Some(error.to_string()),
        }
    }

    /// Applies a changed profile to its window. While the user drags it, the pointer
    /// decides where it is and how large: a new place or size waits for the release.
    pub fn update(&mut self, profile: Profile) {
        let id = profile.guid;
        let Some(window) = self.windows.get_mut(&id) else {
            return;
        };
        let topmost = (window.profile.topmost != profile.topmost).then_some(profile.topmost);
        let moved = placed_anew(&window.profile, &profile);
        let resized =
            (window.profile.width, window.profile.height) != (profile.width, profile.height);
        window.profile = profile;
        if let Some(topmost) = topmost {
            self.desktop.set_topmost(id, topmost);
        }
        if let Some(drag) = window.drag.as_mut() {
            drag.deferred |= moved || resized;
            return;
        }
        if moved {
            self.relocate(id);
            return;
        }
        let rect = Rect {
            width: side(window.profile.width),
            height: side(window.profile.height),
            ..window.rect
        };
        if rect != window.rect {
            self.settle(id, rect);
        }
    }

    /// Lists the monitors again and puts each window where its profile says, showing it
    /// again when its monitor is back.
    pub fn monitors_changed(&mut self) {
        let failure = self.list_monitors();
        let all: Vec<Guid> = self.windows.keys().copied().collect();
        for id in all {
            if let Some(why) = &failure {
                self.tell(id, OverlayEvent::Failed(why.clone()));
            }
            self.relocate(id);
        }
    }

    /// Places again a window that is not on the screen and is not being dragged.
    pub(super) fn show_if_waiting(&mut self, id: Guid) {
        let waiting = self
            .windows
            .get(&id)
            .is_some_and(|w| w.presence != Presence::Shown && w.drag.is_none());
        if waiting {
            self.relocate(id);
        }
    }

    /// Puts a window where its profile says with the monitors as last listed, hiding or
    /// showing it.
    pub(super) fn relocate(&mut self, id: Guid) {
        let Some(window) = self.windows.get_mut(&id) else {
            return;
        };
        let before = window.presence;
        let Placement::At { x, y } = place(&self.monitors, &window.profile) else {
            if before != Presence::Hidden {
                window.presence = Presence::Hidden;
                if before == Presence::Shown {
                    self.desktop.hide(id);
                }
                self.tell(id, OverlayEvent::Hidden);
            }
            return;
        };
        let rect = Rect {
            x,
            y,
            width: side(window.profile.width),
            height: side(window.profile.height),
        };
        window.presence = Presence::Shown;
        self.settle(id, rect);
        if before != Presence::Shown {
            self.desktop.show(id);
            self.tell(id, OverlayEvent::Shown);
        }
    }
}
