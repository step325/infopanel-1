//! Where a window takes its pictures from: the shared frame of its profile. The program
//! implements it over `ip_render::Subscription`, so that this crate does not see Skia.

use std::sync::Arc;
use std::time::Duration;

use ip_frame::Frame;

/// A frame of the profile of a window.
#[derive(Debug, Clone)]
pub struct SourceFrame {
    /// Changes each time the pixels change.
    pub number: u64,
    /// Premultiplied or opaque pixels, BGRA or RGBA, of the size of the profile.
    pub frame: Arc<Frame>,
}

/// The frames of one profile, asked for on the window thread.
pub trait FrameSource: Send {
    /// The frame to show at `now`, a monotonic time, or `None` when there is nothing to
    /// hand over yet. It is asked often and must not block. The source sets the pace; a
    /// frame with the number already on screen is not drawn again.
    fn poll(&mut self, now: Duration) -> Option<SourceFrame>;
}
