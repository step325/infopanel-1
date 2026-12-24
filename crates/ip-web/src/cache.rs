//! The last picture of each profile and format, shared by the clients.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::route::ImageFormat;

/// A lock that a panic of another thread does not close for good: what it guards here
/// is replaced as a whole.
pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Version of the frame and the file made of it.
pub(crate) type Kept = Option<(u64, Arc<Vec<u8>>)>;

/// Whoever holds the lock of a slot encodes; the others wait and take the result.
pub(crate) type Slot = Arc<Mutex<Kept>>;

#[derive(Default)]
pub(crate) struct Pictures {
    slots: Mutex<HashMap<(usize, ImageFormat), Slot>>,
}

impl Pictures {
    /// The slot of a position, forgetting those of positions that are gone.
    pub(crate) fn slot(&self, index: usize, format: ImageFormat, count: usize) -> Slot {
        let mut slots = lock(&self.slots);
        slots.retain(|(position, _), _| *position < count);
        slots.entry((index, format)).or_default().clone()
    }
}
