//! Where each window goes: the monitors, and the changes of the profiles.

use ip_model::{Guid, Profile};
use ip_platform::{Placement, Rect, place};

use super::Engine;
use crate::window::{Presence, layout, placed_anew, side};
use crate::{Desktop, OverlayEvent};

impl<D: Desktop> Engine<D> {
    /// The only place where the list of the monitors is replaced. When names or bounds
    /// differ from the last one they were rearranged: the windows being dragged are
    /// marked, the others are placed again, all but `placing`, which the caller places.
    /// True when they were rearranged; a list that cannot be had changes nothing.
    pub(super) fn refresh_monitors(&mut self, placing: Option<Guid>) -> Result<bool, String> {
        let monitors = self.desktop.monitors().map_err(|error| error.to_string())?;
        let rearranged = layout(&monitors) != layout(&self.monitors);
        self.monitors = monitors;
        if !rearranged {
            return Ok(false);
        }
        let all: Vec<Guid> = self.windows.keys().copied().collect();
        for id in all {
            match self.windows.get_mut(&id).and_then(|w| w.drag.as_mut()) {
                Some(drag) => {
                    (drag.deferred, drag.rearranged) = (true, true);
                    drag.seen.extend(layout(&self.monitors));
                }
                None if placing != Some(id) => self.relocate(id),
                None => {}
            }
        }
        Ok(true)
    }

    /// Lists the monitors again for one window, telling it when they cannot be had.
    pub(super) fn refresh_monitors_for(&mut self, id: Guid, placing: Option<Guid>) {
        if let Err(why) = self.refresh_monitors(placing) {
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
            self.refresh_monitors_for(id, Some(id));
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

    /// The system announced a change of the displays: the monitors are listed again and
    /// every window that is not being dragged is put where its profile says, as the
    /// system may have moved it (`SystemEvents_DisplaySettingsChanged`). A dragged one
    /// waits for the release, unless its profile has no monitor left to be on, and then
    /// it is hidden at once, also when the list was already up to date.
    pub fn monitors_changed(&mut self) {
        let listed = self.refresh_monitors(None);
        self.tell_all_if_unlisted(&listed);
        let rearranged = matches!(listed, Ok(true));
        let all: Vec<Guid> = self.windows.keys().copied().collect();
        for id in all {
            let dragged = self.windows.get(&id).is_some_and(|w| w.drag.is_some());
            // A rearrangement has placed the resting windows already.
            let due = match dragged {
                true => self.has_no_monitor(id),
                false => !rearranged,
            };
            if due {
                self.relocate(id);
            }
        }
    }

    /// The work area of a monitor changed, as a taskbar does: the monitors are listed
    /// again, and no window moves unless they turn out to be rearranged.
    pub fn work_area_changed(&mut self) {
        let listed = self.refresh_monitors(None);
        self.tell_all_if_unlisted(&listed);
    }

    fn tell_all_if_unlisted(&mut self, listed: &Result<bool, String>) {
        let Err(why) = listed else {
            return;
        };
        let all: Vec<Guid> = self.windows.keys().copied().collect();
        for id in all {
            self.tell(id, OverlayEvent::Failed(why.clone()));
        }
    }

    /// Whether the profile of a window has no monitor to be on.
    fn has_no_monitor(&self, id: Guid) -> bool {
        self.windows
            .get(&id)
            .is_some_and(|window| place(&self.monitors, &window.profile) == Placement::Hidden)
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
