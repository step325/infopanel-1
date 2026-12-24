//! The turns of the helpers: each may take 512 MiB, so only two run at once, and those
//! who wait go in the order they came.

use std::sync::{Condvar, Mutex, PoisonError};

const AT_ONCE: usize = 2;

#[derive(Default)]
struct State {
    /// The number the next one to come takes.
    next: u64,
    /// The number of the next one to go.
    serving: u64,
    running: usize,
}

struct Queue {
    state: Mutex<State>,
    moved: Condvar,
}

static QUEUE: Queue = Queue::new();

/// A place among the running helpers, given back when dropped.
pub(super) struct Turn(&'static Queue);

impl Queue {
    const fn new() -> Self {
        let state = State {
            next: 0,
            serving: 0,
            running: 0,
        };
        Self {
            state: Mutex::new(state),
            moved: Condvar::new(),
        }
    }

    fn take(&'static self) -> Turn {
        // The counts stay right whoever panicked holding them: each is one step.
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let number = state.next;
        state.next += 1;
        let waited = self.moved.wait_while(state, |state| {
            state.serving != number || state.running >= AT_ONCE
        });
        let mut state = waited.unwrap_or_else(PoisonError::into_inner);
        state.serving += 1;
        state.running += 1;
        // The next in line may find the other place free.
        self.moved.notify_all();
        Turn(self)
    }
}

/// Waits for a free place.
pub(super) fn take() -> Turn {
    QUEUE.take()
}

impl Drop for Turn {
    fn drop(&mut self) {
        let mut state = self.0.state.lock().unwrap_or_else(PoisonError::into_inner);
        state.running -= 1;
        self.0.moved.notify_all();
    }
}

#[cfg(test)]
mod tests;
