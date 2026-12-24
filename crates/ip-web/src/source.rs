//! What the server shows, supplied by the program.

use std::error::Error;
use std::sync::Arc;

use ip_frame::Frame;

/// What the list page says about a profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileSummary {
    /// Name of the profile, as typed by the user.
    pub name: String,
    /// Width of its canvas, in pixels.
    pub width: i32,
    /// Height of its canvas.
    pub height: i32,
}

/// The profiles and their pictures. The methods are called from the threads of the
/// server, several at a time.
///
/// A profile is known by its position in the list, from 0, as in the original: after a
/// reorder an address shows another profile.
pub trait PanelSource: Send + Sync {
    /// Every profile in the order of the list, the inactive ones too.
    fn profiles(&self) -> Vec<ProfileSummary>;

    /// The latest picture of the profile at this position. It is asked at every
    /// request of an image, so this is where a source that draws only on demand
    /// learns that somebody is watching. None, while there is no picture yet, makes
    /// the client try again.
    ///
    /// The frame has one byte per color channel (RGB, BGR, RGBA or BGRA). Frames with
    /// the same [`Frame::version`] are encoded once.
    fn frame(&self, index: usize) -> Option<Arc<Frame>>;

    /// A picture of the profile at this position could not be made, so the clients
    /// get an empty 500: this is the only place where the reason can be read. Called
    /// when a picture format starts to fail and when its reason changes, not again
    /// until one has been made: a panel being drawn has a new frame every time.
    /// Nothing is done by default.
    fn failed(&self, index: usize, error: &dyn Error) {
        let _ = (index, error);
    }

    /// The `WebServerRefreshRate` setting: milliseconds a page waits before the next
    /// picture. Read at every request of a page, like the original.
    fn refresh_rate_ms(&self) -> i32;
}
