//! Putting the pictures on the windows.

use std::time::Duration;

use ip_model::Guid;
use ip_platform::Rect;

use super::Engine;
use crate::window::Presence;
use crate::{Desktop, OverlayEvent};

/// The original writes the size in the profile this long after it last changed
/// (`DisplayWindow.xaml.cs:97-101`), and the picture follows.
const RESIZE_PAUSE: Duration = Duration::from_millis(300);

impl<D: Desktop> Engine<D> {
    /// Gives a window its rectangle, redrawing the picture it has in it.
    pub(super) fn settle(&mut self, id: Guid, rect: Rect) {
        let Some(window) = self.windows.get_mut(&id) else {
            return;
        };
        window.rect = rect;
        if window.picture.is_some() {
            self.draw(id);
        } else {
            self.desktop.place(id, rect);
        }
    }

    /// Draws the picture of a window, telling a failure once until a drawing succeeds.
    pub(super) fn draw(&mut self, id: Guid) {
        let Some(window) = self.windows.get_mut(&id) else {
            return;
        };
        let Some(picture) = window.picture.as_ref() else {
            return;
        };
        match self.desktop.present(id, window.rect, picture) {
            Ok(()) => window.failed = false,
            Err(error) => {
                // Draw it again when the source hands it over again.
                window.drawn = None;
                if !window.failed {
                    window.failed = true;
                    self.tell(id, OverlayEvent::Failed(error.to_string()));
                }
            }
        }
    }

    /// To be called often while [`Engine::needs_ticks`]: draws the new pictures of the
    /// shown windows and tells the sizes that have stopped changing. `now` is a
    /// monotonic time.
    pub fn tick(&mut self, now: Duration) {
        let shown: Vec<Guid> = self
            .windows
            .iter()
            .filter(|(_, window)| window.presence == Presence::Shown)
            .map(|(&id, _)| id)
            .collect();
        for id in shown {
            self.take_frame(id, now);
            self.tell_settled_size(id, now);
        }
    }

    fn take_frame(&mut self, id: Guid, now: Duration) {
        let Some(window) = self.windows.get_mut(&id) else {
            return;
        };
        let Some(new) = window.source.poll(now) else {
            return;
        };
        if window.drawn != Some(new.number) {
            window.drawn = Some(new.number);
            window.picture = Some(new.frame);
            self.draw(id);
        }
    }

    fn tell_settled_size(&mut self, id: Guid, now: Duration) {
        let Some(window) = self.windows.get_mut(&id) else {
            return;
        };
        let size = (window.rect.width, window.rect.height);
        let Some(drag) = window.drag.as_mut() else {
            return;
        };
        if drag.told == size || now.saturating_sub(drag.changed) < RESIZE_PAUSE {
            return;
        }
        drag.told = size;
        let (width, height) = size;
        self.tell(id, OverlayEvent::Resized { width, height });
    }
}
