//! A picture of the video, and the buffers the pictures are read into.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use ip_frame::Frame;

/// Buffers kept for the next frames.
const SPARE: usize = 3;

/// A picture of a video and the instant it belongs to.
#[derive(Debug, Clone)]
pub struct VideoFrame {
    /// The picture: BGRA, opaque, of the size of the player.
    pub picture: Arc<Frame>,
    /// Instant of the video shown, from its beginning.
    pub position: Duration,
    /// Grows by one with every frame the player hands out.
    pub sequence: u64,
}

/// Buffers of the pictures nobody holds any more, so that each frame does not ask the
/// system for some megabytes.
#[derive(Debug, Default)]
pub(crate) struct Pool(Mutex<Vec<Vec<u8>>>);

impl Pool {
    fn spare(&self) -> std::sync::MutexGuard<'_, Vec<Vec<u8>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A buffer of `length` bytes, whatever is in them.
    pub(crate) fn take(&self, length: usize) -> Vec<u8> {
        let mut buffer = self.spare().pop().unwrap_or_default();
        buffer.resize(length, 0);
        buffer
    }

    /// Keeps the buffer of a frame that no consumer holds.
    pub(crate) fn give_back(&self, old: VideoFrame) {
        if let Some(picture) = Arc::into_inner(old.picture) {
            let mut spare = self.spare();
            if spare.len() < SPARE {
                spare.push(picture.into_data());
            }
        }
    }
}
