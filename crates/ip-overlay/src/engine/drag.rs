//! The drags of the window itself and of its border, and what they leave to be saved
//! (`DisplayWindow.xaml.cs:916-937` and `:366-380`).

use std::time::Duration;

use ip_model::Guid;
use ip_platform::{Rect, remember};

use super::Engine;
use crate::window::Drag;
use crate::{Desktop, Gesture, OverlayEvent, Placed, Point};

impl<D: Desktop> Engine<D> {
    pub(super) fn begin(&mut self, id: Guid, now: Duration, gesture: impl FnOnce(Rect) -> Gesture) {
        if let Some(window) = self.windows.get_mut(&id) {
            let rect = window.rect;
            window.drag = Some(Drag::new(gesture(rect), rect, now));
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
        let Some(window) = self.windows.get_mut(&id) else {
            return;
        };
        let Some(drag) = window.drag.take() else {
            return;
        };
        let rect = window.rect;
        let mut events = Vec::new();
        // A size told on the way may be in the profile already, also when the window is
        // back to the one it began with.
        let began = (drag.start.width, drag.start.height);
        if (rect.width, rect.height) != began || drag.told != began {
            window.profile.width = rect.width;
            window.profile.height = rect.height;
        }
        if (rect.width, rect.height) != drag.told {
            events.push(OverlayEvent::Resized {
                width: rect.width,
                height: rect.height,
            });
        }
        // A click that moves nothing saves nothing: the original would give the profile
        // the monitor it had only fallen back to.
        let moved = (rect.x, rect.y) != (drag.start.x, drag.start.y);
        if moved && remember(&mut window.profile, &self.monitors, rect.x, rect.y) {
            events.push(OverlayEvent::Moved(Placed {
                target_window: window.profile.target_window.clone(),
                window_x: window.profile.window_x,
                window_y: window.profile.window_y,
            }));
        }
        for event in events {
            self.tell(id, event);
        }
        // Where the pointer moved the window, the profile now says so too.
        if drag.deferred {
            self.relocate(id);
        }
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
