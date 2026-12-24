//! The helper of LibreHardwareMonitor while the settings change: the old one is ended
//! before the new one is started (`ConfigModel.cs:417-434`).

#[cfg(test)]
mod tests;

use std::io;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use super::{Asked, SOURCE, STOP_LIMIT};
use crate::latest::Latest;
use crate::logging::Log;

/// What a running helper can be told.
pub(super) trait Helper: Send + 'static {
    fn set_storage(&self, on: bool);
    /// Ends it and waits for that.
    fn end(self) -> Result<(), String>;
}

type Slot<S> = Arc<Mutex<Option<S>>>;

fn lock<S>(slot: &Slot<S>) -> MutexGuard<'_, Option<S>> {
    slot.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the worker holds.
struct Change<S, F> {
    slot: Slot<S>,
    /// What the running helper was started as.
    started: Asked,
    start: F,
    log: Log,
}

impl<S: Helper, F: FnMut(Asked) -> Option<S>> Change<S, F> {
    fn to(&mut self, wanted: Asked) {
        let running = lock(&self.slot);
        if wanted.enabled
            && wanted.same_source(&self.started)
            && let Some(service) = running.as_ref()
        {
            service.set_storage(wanted.storage);
            return;
        }
        drop(running);
        // Out of the slot first: the interface is not held while the old one ends.
        let old = lock(&self.slot).take();
        if let Some(Err(why)) = old.map(Helper::end) {
            self.log.warning(SOURCE, &why);
        }
        self.started = wanted.clone();
        // Also when off: the reason of an earlier failure goes.
        let started = (self.start)(wanted);
        *lock(&self.slot) = started;
    }
}

/// The helper there is, changed by one worker.
pub(super) struct Supervised<S> {
    slot: Slot<S>,
    worker: Latest<Asked>,
    log: Log,
}

impl<S: Helper> Supervised<S> {
    /// Around `running`, started as `asked`; `start` starts another one.
    pub(super) fn new(
        running: Option<S>,
        asked: Asked,
        start: impl FnMut(Asked) -> Option<S> + Send + 'static,
        log: Log,
    ) -> Self {
        let slot = Arc::new(Mutex::new(running));
        let mut change = Change {
            slot: slot.clone(),
            started: asked,
            start,
            log: log.clone(),
        };
        let worker = Latest::new(move |wanted| change.to(wanted));
        Self { slot, worker, log }
    }

    /// Changes the helper as `wanted`, after what is being changed already.
    pub(super) fn ask(&self, wanted: Asked) -> io::Result<()> {
        self.worker.ask(wanted)
    }

    /// The helper running now.
    pub(super) fn running(&self) -> MutexGuard<'_, Option<S>> {
        lock(&self.slot)
    }

    /// Waits until the helper is as last asked, `limit` at most.
    pub(super) fn settle(&self, limit: Duration) -> bool {
        self.worker.settle(limit)
    }

    /// Waits for what is being changed, then ends the helper.
    pub(super) fn stop(self) {
        // One helper to end and one to start.
        if !self.settle(STOP_LIMIT * 2) {
            let why = "the helper is still being changed";
            self.log.warning(SOURCE, why);
        }
        let running = self.running().take();
        if let Some(Err(why)) = running.map(Helper::end) {
            self.log.warning(SOURCE, &why);
        }
    }
}
