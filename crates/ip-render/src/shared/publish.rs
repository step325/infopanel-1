//! Handing over the frames just drawn: the clean one of everybody and, beside it, that
//! of the windows.

use std::sync::Arc;

use ip_frame::Frame;
use ip_model::Guid;

use super::{NumberedFrame, SharedFrames};

/// Puts `frame` in `kept` under `number` unless its pixels are those there; true if
/// it did.
fn replace(kept: &mut Option<NumberedFrame>, frame: Frame, number: u64) -> bool {
    let same = kept.as_ref().is_some_and(|latest| {
        let old = &latest.frame;
        (old.width(), old.height()) == (frame.width(), frame.height()) && old.data() == frame.data()
    });
    if !same {
        let frame = Arc::new(frame);
        *kept = Some(NumberedFrame { number, frame });
    }
    !same
}

impl SharedFrames {
    /// Hands over the frame just drawn. It gets a new number only when its pixels differ
    /// from the last one; a profile nobody consumes keeps nothing. True if it did.
    pub fn publish(&self, profile: Guid, frame: Frame) -> bool {
        self.publish_banded(profile, frame, None)
    }

    /// The same with `banded`, the frame the windows alone are to see in its place (the
    /// `FPS` band, the marks of the editor); `None` shows them `frame` again. Says whether
    /// `frame` changed.
    pub fn publish_banded(&self, profile: Guid, frame: Frame, banded: Option<Frame>) -> bool {
        let mut state = self.lock();
        let (first, second) = (state.next(), state.next());
        let Some(shared) = state.profiles.get_mut(&profile) else {
            return false;
        };
        let changed = replace(&mut shared.latest, frame, first);
        let of_windows = match banded {
            Some(banded) => replace(&mut shared.banded, banded, second),
            None => shared.banded.take().is_some(),
        };
        drop(state);
        if changed || of_windows {
            self.published.notify_all();
        }
        changed
    }
}
