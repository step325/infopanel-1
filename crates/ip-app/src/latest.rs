//! One worker for what may be asked again while it is being done: one thing at a time,
//! and the last asked is the last done. The original waits its turn in the same way
//! (`ConfigModel`: `_validateStartupSemaphore`, `await LibreMonitor.StopAsync()`).

#[cfg(test)]
mod tests;

use std::io;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

struct Slot<T> {
    /// Asked for and not yet begun.
    wanted: Option<T>,
    /// A thread is at work.
    busy: bool,
}

struct Shared<T> {
    slot: Mutex<Slot<T>>,
    idle: Condvar,
    apply: Mutex<Box<dyn FnMut(T) + Send>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Does what was asked until nothing is left.
fn work<T>(shared: &Shared<T>) {
    let mut apply = lock(&shared.apply);
    loop {
        let next = {
            let mut slot = lock(&shared.slot);
            let next = slot.wanted.take();
            slot.busy = next.is_some();
            next
        };
        let Some(next) = next else {
            break;
        };
        apply(next);
    }
    shared.idle.notify_all();
}

/// The worker; its thread lives only while there is something to do.
pub(crate) struct Latest<T>(Arc<Shared<T>>);

impl<T: Send + 'static> Latest<T> {
    pub(crate) fn new(apply: impl FnMut(T) + Send + 'static) -> Self {
        let slot = Slot {
            wanted: None,
            busy: false,
        };
        Self(Arc::new(Shared {
            slot: Mutex::new(slot),
            idle: Condvar::new(),
            apply: Mutex::new(Box::new(apply)),
        }))
    }

    /// Asks for `wanted`: what was asked before and not yet begun is not done.
    pub(crate) fn ask(&self, wanted: T) -> io::Result<()> {
        // Held until the thread is counted: it waits for this lock before it looks.
        let mut slot = lock(&self.0.slot);
        slot.wanted = Some(wanted);
        if !slot.busy {
            let shared = self.0.clone();
            thread::Builder::new().spawn(move || work(&shared))?;
            slot.busy = true;
        }
        Ok(())
    }

    /// Waits until nothing is left to do, `limit` at most; false if that was not enough.
    pub(crate) fn settle(&self, limit: Duration) -> bool {
        let slot = lock(&self.0.slot);
        let waited = self
            .0
            .idle
            .wait_timeout_while(slot, limit, |slot| slot.busy);
        !waited.unwrap_or_else(PoisonError::into_inner).0.busy
    }
}
