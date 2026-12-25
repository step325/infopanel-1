//! The threads of the panels, and what stops them all from a thread that does not run
//! them: the system is answered at a suspend and at the end of the session while a
//! window of its own may be holding the interface (`App.xaml.cs:400-437` stops them off
//! the interface thread too).

use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use ip_panels::PanelSet;
use ip_transport::StopSignal;

use super::observer::SOURCE;
use crate::logging::Log;

/// How often the panels waited for are looked at.
const LOOKED_EVERY: Duration = Duration::from_millis(20);

struct Shared {
    set: Mutex<PanelSet>,
    /// Raised before the panels are stopped: none starts while it is.
    pulled: AtomicBool,
    /// The session is ending: the thread of the program does not wait for the panels.
    ending: AtomicBool,
    log: Log,
}

#[cfg(test)]
mod tests;

/// The threads of the panels; clones share them.
#[derive(Clone)]
pub(crate) struct Brake(Arc<Shared>);

impl Brake {
    pub(super) fn new(log: Log) -> Self {
        Self(Arc::new(Shared {
            set: Mutex::default(),
            pulled: AtomicBool::new(false),
            ending: AtomicBool::new(false),
            log,
        }))
    }

    /// The threads there are, to be held for a short while only.
    pub(super) fn set(&self) -> MutexGuard<'_, PanelSet> {
        self.0.set.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn is_pulled(&self) -> bool {
        self.0.pulled.load(Ordering::SeqCst)
    }

    pub(super) fn is_ending(&self) -> bool {
        self.0.ending.load(Ordering::SeqCst)
    }

    /// The session ends: no panel starts any more. To be said before the program is
    /// told of it; who says it then waits for the panels with [`Brake::pull`].
    pub(crate) fn end(&self) {
        self.0.ending.store(true, Ordering::SeqCst);
        self.0.pulled.store(true, Ordering::SeqCst);
    }

    /// Starts the panel `id`; false while the brake is pulled, and while its earlier
    /// thread has not ended.
    pub(super) fn start(
        &self,
        id: &str,
        job: impl FnOnce(&StopSignal) + Send + 'static,
    ) -> io::Result<bool> {
        let mut set = self.set();
        // Looked at under the lock: a pull either is seen here or stops what starts.
        if self.is_pulled() {
            return Ok(false);
        }
        set.start(id, job)
    }

    /// Stops every panel and waits `limit` for them; none starts until
    /// [`Brake::release`]. One that has not ended by then is left to finish by itself.
    /// The lock is taken for a look alone: the end of the session, which comes while
    /// the end of the program is waiting, does not stay behind it.
    pub(crate) fn pull(&self, limit: Duration) {
        self.0.pulled.store(true, Ordering::SeqCst);
        let deadline = Instant::now() + limit;
        let mut late = self.set().stop_all(Duration::ZERO);
        while !late.is_empty() && Instant::now() < deadline {
            thread::sleep(LOOKED_EVERY.min(deadline.saturating_duration_since(Instant::now())));
            late = self.set().stop_all(Duration::ZERO);
        }
        for identity in late {
            let why = "did not stop in time";
            self.0.log.warning(SOURCE, &format!("{identity}: {why}"));
        }
    }

    /// Lets the panels start again.
    pub(crate) fn release(&self) {
        self.0.pulled.store(false, Ordering::SeqCst);
    }
}
