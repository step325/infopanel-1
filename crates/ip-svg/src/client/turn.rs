//! The turns of the helpers: each may take 512 MiB, so only two run at once.

use std::sync::{Condvar, Mutex, PoisonError};

const AT_ONCE: usize = 2;

static RUNNING: Mutex<usize> = Mutex::new(0);
static FREED: Condvar = Condvar::new();

/// A place among the running helpers, given back when dropped.
pub(super) struct Turn(());

/// Waits for a free place.
pub(super) fn take() -> Turn {
    // A count stays right whoever panicked holding it: it is changed in one step.
    let running = RUNNING.lock().unwrap_or_else(PoisonError::into_inner);
    let waited = FREED.wait_while(running, |running| *running >= AT_ONCE);
    let mut running = waited.unwrap_or_else(PoisonError::into_inner);
    *running += 1;
    Turn(())
}

impl Drop for Turn {
    fn drop(&mut self) {
        *RUNNING.lock().unwrap_or_else(PoisonError::into_inner) -= 1;
        FREED.notify_one();
    }
}

#[cfg(test)]
#[allow(clippy::panic)]
mod tests {
    use std::thread;

    use super::take;

    #[test]
    fn a_turn_is_given_back_even_by_a_panic() {
        for _ in 0..3 {
            let lost = thread::spawn(|| {
                let _turn = take();
                panic!("lost while reading");
            });
            assert!(lost.join().is_err());
        }
        let _both = (take(), take());
    }
}
