//! A few places for the hosts that are starting, so that many plugins turned on together do
//! not start as many .NET processes at once. The original starts one at a time
//! (`PluginMonitor.cs:265-273`).

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// Hosts that may be starting at the same time.
const STARTS_AT_ONCE: usize = 4;

/// The places left.
pub(super) struct Gate(Mutex<usize>);

/// One place, free again when dropped.
pub(super) struct Place(Arc<Gate>);

impl Default for Gate {
    fn default() -> Self {
        Self(Mutex::new(STARTS_AT_ONCE))
    }
}

impl Gate {
    fn free(&self) -> MutexGuard<'_, usize> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A place, if one is free. It does not wait, so that the caller can be stopped.
    pub(super) fn try_enter(self: &Arc<Self>) -> Option<Place> {
        let mut free = self.free();
        *free = free.checked_sub(1)?;
        Some(Place(self.clone()))
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        *self.0.free() += 1;
    }
}
