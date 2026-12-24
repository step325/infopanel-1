//! The request to stop a driver, which ends its long waits.

use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

#[derive(Debug, Default)]
struct Flag {
    stopped: Mutex<bool>,
    raised: Condvar,
}

/// Raised once to stop a driver; it stays raised. Clones share it.
#[derive(Debug, Clone, Default)]
pub struct StopSignal {
    flag: Arc<Flag>,
}

impl StopSignal {
    /// A signal not raised.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Raises the signal and wakes whoever waits for it.
    pub fn stop(&self) {
        let stopped = &self.flag.stopped;
        *stopped.lock().unwrap_or_else(PoisonError::into_inner) = true;
        self.flag.raised.notify_all();
    }

    /// Whether the signal has been raised.
    #[must_use]
    pub fn is_stopped(&self) -> bool {
        let stopped = &self.flag.stopped;
        *stopped.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Blocks the thread for `duration` or until the signal is raised, and
    /// returns whether it was.
    #[must_use]
    pub fn wait_timeout(&self, duration: Duration) -> bool {
        let stopped = &self.flag.stopped;
        let guard = stopped.lock().unwrap_or_else(PoisonError::into_inner);
        let (guard, _) = self
            .flag
            .raised
            .wait_timeout_while(guard, duration, |stopped| !*stopped)
            .unwrap_or_else(PoisonError::into_inner);
        *guard
    }

    /// Whether both are clones of one signal.
    pub(crate) fn same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.flag, &other.flag)
    }
}
