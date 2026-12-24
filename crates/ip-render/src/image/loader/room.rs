//! How many bytes of downloaded SVG files wait for the helper. Without a bound the
//! threads of the web download on while it is behind, as many files as a profile names.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The most bytes that wait in the SVG line: two files of the largest size.
const WAITING: usize = 2 * ip_svg::LARGEST;

/// The bytes waiting.
#[derive(Clone, Default)]
pub(super) struct Waiting(Arc<AtomicUsize>);

/// Bytes counted among those waiting, until dropped.
pub(super) struct Room {
    waiting: Waiting,
    bytes: usize,
}

impl Waiting {
    /// Room for `bytes` more, if there is.
    pub(super) fn take(&self, bytes: usize) -> Option<Room> {
        // Counted first and given back if too much: two at once may both be refused,
        // which only means that their threads measure the files themselves.
        let room = Room {
            waiting: self.clone(),
            bytes,
        };
        let held = self.0.fetch_add(bytes, Ordering::SeqCst);
        (held.saturating_add(bytes) <= WAITING).then_some(room)
    }
}

impl Drop for Room {
    fn drop(&mut self) {
        self.waiting.0.fetch_sub(self.bytes, Ordering::SeqCst);
    }
}
