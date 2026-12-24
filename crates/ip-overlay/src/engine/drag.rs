//! The drags of the window itself and of its border, and what they leave to be saved
//! (`DisplayWindow.xaml.cs:916-937` and `:366-380`).

use std::time::Duration;

use ip_model::{Guid, Profile};
use ip_platform::{Monitor, Placement, Rect, place, remember};

use super::Engine;
use crate::geometry::holds;
use crate::window::{Drag, layout};
use crate::{Desktop, Gesture, OverlayEvent, Placed, Point};

impl<D: Desktop> Engine<D> {
    pub(super) fn begin(&mut self, id: Guid, now: Duration, gesture: impl FnOnce(Rect) -> Gesture) {
        let seen = layout(&self.monitors);
        if let Some(window) = self.windows.get_mut(&id) {
            let rect = window.rect;
            window.drag = Some(Drag::new(gesture(rect), rect, now, seen));
        }
    }

    pub(super) fn follow(&mut self, id: Guid, to: Point, now: Duration) {
        let Some(window) = self.windows.get_mut(&id) else {
            return;
        };
        let Some(drag) = window.drag.as_mut() else {
            return;
        };
        let rect = drag.gesture.follow(to);
        if rect == window.rect {
            return;
        }
        drag.rearranged = false;
        if (rect.width, rect.height) != (window.rect.width, window.rect.height) {
            drag.changed = now;
        }
        self.put(id, rect);
    }

    /// Gives a window a rectangle: a move keeps the picture shown, a new size redraws it.
    fn put(&mut self, id: Guid, rect: Rect) {
        let Some(window) = self.windows.get_mut(&id) else {
            return;
        };
        if (rect.width, rect.height) != (window.rect.width, window.rect.height) {
            self.settle(id, rect);
        } else {
            window.rect = rect;
            self.desktop.place(id, rect);
        }
    }

    /// Ends the drag of a window and tells what is to be saved.
    pub(super) fn end(&mut self, id: Guid) {
        // Read before the last look: a change found only now is not one that was told.
        let drag = self.windows.get(&id).and_then(|w| w.drag.as_ref());
        let unmoved = drag.is_some_and(|drag| drag.rearranged);
        self.look_again(id);
        let Some(window) = self.windows.get_mut(&id) else {
            return;
        };
        let Some(drag) = window.drag.take() else {
            return;
        };
        let resized = new_size(&mut window.profile, &drag, window.rect);
        let moved = new_place(
            &mut window.profile,
            &self.monitors,
            &drag,
            window.rect,
            unmoved,
        );
        for event in resized.into_iter().chain(moved) {
            self.tell(id, event);
        }
        // Where the pointer moved the window, the profile now says so too.
        if drag.deferred {
            self.relocate(id);
        }
    }

    /// Before a drag with something to save or to place ends, the monitors are listed
    /// again: a change of them may not have been told.
    fn look_again(&mut self, id: Guid) {
        let due = self.windows.get(&id).is_some_and(|window| {
            window.drag.as_ref().is_some_and(|drag| {
                drag.deferred || (window.rect.x, window.rect.y) != (drag.start.x, drag.start.y)
            })
        });
        if !due {
            return;
        }
        self.refresh_monitors_for(id, None);
    }

    /// Esc: the window goes back to where the drag began and nothing of the drag is
    /// saved, as in the modal loop of Windows that the original drags with.
    pub(super) fn cancel(&mut self, id: Guid) {
        let Some(window) = self.windows.get(&id) else {
            return;
        };
        let Some(start) = window.drag.as_ref().map(|drag| drag.start) else {
            return;
        };
        if window.rect != start {
            self.put(id, start);
        }
        // Back where it began, the drag ends as one that did nothing.
        self.end(id);
    }
}

/// Gives the profile the size the drag left, and says it when the program has another.
fn new_size(profile: &mut Profile, drag: &Drag, rect: Rect) -> Option<OverlayEvent> {
    let size = (rect.width, rect.height);
    // A size told on the way may be in the profile already, also when the window is back
    // to the one it began with.
    let began = (drag.start.width, drag.start.height);
    if size != began || drag.told != began {
        (profile.width, profile.height) = size;
    }
    let (width, height) = size;
    (size != drag.told).then_some(OverlayEvent::Resized { width, height })
}

/// Gives the profile the place the drag left, and says it. Nothing is saved of a click
/// that moves nothing, where the original would give the profile the monitor it had only
/// fallen back to; nor when the monitors were rearranged and the pointer has not moved
/// the window since (`unmoved`); nor of a position that was on a monitor which has
/// changed and is on none now; nor when the monitor of the profile is gone and the window
/// was left where one has disappeared.
fn new_place(
    profile: &mut Profile,
    monitors: &[Monitor],
    drag: &Drag,
    rect: Rect,
    unmoved: bool,
) -> Option<OverlayEvent> {
    let corner = Point {
        x: rect.x,
        y: rect.y,
    };
    let still = (rect.x, rect.y) == (drag.start.x, drag.start.y);
    let gone = place(monitors, profile) == Placement::Hidden
        && on_a_vanished_monitor(&drag.seen, monitors, corner);
    let lost = unmoved || left_behind(&drag.seen, monitors, corner);
    if still || gone || lost || !remember(profile, monitors, rect.x, rect.y) {
        return None;
    }
    Some(OverlayEvent::Moved(Placed {
        target_window: profile.target_window.clone(),
        window_x: profile.window_x,
        window_y: profile.window_y,
    }))
}

/// Whether `at` was on a monitor, as seen during the drag, that is not the same now
/// (name and bounds), and no monitor holds it now. A point past the edges of monitors
/// that have not changed is not lost.
fn left_behind(seen: &[(String, Rect)], now: &[Monitor], at: Point) -> bool {
    let same = |name: &String, bounds: Rect| {
        now.iter()
            .any(|monitor| &monitor.device_name == name && monitor.bounds == bounds)
    };
    let was_on_one_changed = seen
        .iter()
        .any(|(name, bounds)| holds(*bounds, at) && !same(name, *bounds));
    was_on_one_changed && !now.iter().any(|monitor| holds(monitor.bounds, at))
}

/// Whether `at` was on a monitor, as seen during the drag, whose name is not there now.
fn on_a_vanished_monitor(seen: &[(String, Rect)], now: &[Monitor], at: Point) -> bool {
    seen.iter().any(|(name, bounds)| {
        holds(*bounds, at) && !now.iter().any(|monitor| &monitor.device_name == name)
    })
}
