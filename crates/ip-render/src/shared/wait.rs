//! The sleep of the drawing thread, which whoever changes what is due can cut short.

use std::sync::PoisonError;
use std::time::{Duration, Instant};

use super::{SharedFrames, State};

/// How long until a profile is due at `now`. The slot of a profile that has gained a
/// faster consumer is brought forward once and kept: recomputed from the time of every
/// look it would move away with it.
fn soonest(state: &mut State, now: Duration) -> Option<Duration> {
    let waits = state.profiles.values_mut().map(|shared| {
        let rate = shared.fastest();
        shared.drawing.hasten(now, rate);
        shared.drawing.remaining(now)
    });
    waits.min()
}

impl SharedFrames {
    /// For the drawing thread, after [`due`](SharedFrames::due): sleeps until a profile
    /// is due, `limit` at most. `now` is the time on the clock of `due`. A consumer that
    /// comes or changes its rate is taken into account at once, so a thread with nobody
    /// to draw for does not sleep through its arrival. `false` once
    /// [`stop`](SharedFrames::stop) has been called.
    pub fn wait_due(&self, now: Duration, limit: Duration) -> bool {
        let started = Instant::now();
        let mut state = self.lock();
        loop {
            if state.stopped {
                return false;
            }
            let passed = started.elapsed();
            let left = limit.saturating_sub(passed);
            let wait = soonest(&mut state, now + passed).map_or(left, |due| due.min(left));
            if wait.is_zero() {
                return true;
            }
            let woken = self.wake.wait_timeout(state, wait);
            state = woken.unwrap_or_else(PoisonError::into_inner).0;
        }
    }

    /// Ends the waits of the drawing thread, this one and all that follow.
    pub fn stop(&self) {
        self.lock().stopped = true;
        self.wake.notify_all();
    }
}
