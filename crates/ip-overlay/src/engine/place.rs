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

    /// Lists the monitors again for one window, telling it when they cannot be had.
    pub(super) fn list_monitors_for(&mut self, id: Guid) {
        if let Some(why) = self.list_monitors() {
            self.tell(id, OverlayEvent::Failed(why));
        }
    }

    /// Applies a changed profile to its window, with the monitors there are now when it
    /// is to be placed (`DisplayWindow.xaml.cs:838-840`). While the user drags it, the
    /// pointer decides where it is and how large: a new place or size waits for the
    /// release.
    pub fn update(&mut self, profile: Profile) {
        let id = profile.guid;
        if self.take_profile(profile) {
            self.list_monitors_for(id);
            self.relocate(id);
        }
    }

    /// Takes a changed profile into its window, all but where it goes: true when the
    /// window is to be placed, for a new place or to try again for one that is waiting.
    pub(super) fn take_profile(&mut self, profile: Profile) -> bool {
        let id = profile.guid;
        let Some(window) = self.windows.get_mut(&id) else {
            return false;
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
            return false;
        }
        if moved || window.presence != Presence::Shown {
            return true;
        }
        let rect = Rect {
            width: side(window.profile.width),
            height: side(window.profile.height),
            ..window.rect
        };
        if rect != window.rect {
            self.settle(id, rect);
        }
        false
    }

    /// Lists the monitors again and puts each window where its profile says, showing it
    /// again when its monitor is back. A window being dragged waits for the release.
    pub fn monitors_changed(&mut self) {
        let failure = self.list_monitors();
        let all: Vec<Guid> = self.windows.keys().copied().collect();
        for id in all {
            if let Some(why) = &failure {
                self.tell(id, OverlayEvent::Failed(why.clone()));
            }
            if self.windows.get(&id).is_some_and(|w| w.drag.is_some()) {
                self.rearranged(id);
            } else {
                self.relocate(id);
            }
        }
    }

    /// The monitors changed under a drag: the pointer keeps the window until the
    /// release, unless its profile has no monitor to be on, and then it is hidden.
    pub(super) fn rearranged(&mut self, id: Guid) {
        let Some(window) = self.windows.get_mut(&id) else {
            return;
        };
        let Some(drag) = window.drag.as_mut() else {
            return;
        };
        drag.deferred = true;
        drag.rearranged = true;
        if place(&self.monitors, &window.profile) == Placement::Hidden {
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
