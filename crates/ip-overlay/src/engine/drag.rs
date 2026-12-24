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
        if (rect.width, rect.height) != (drag.start.width, drag.start.height) {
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
    }
}
