//! A clock that only moves when told to.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::lock;
use crate::{Clock, StopSignal, WallTime};

#[derive(Debug, Default)]
struct ClockState {
    now: Duration,
    /// Wall clock at `now` zero.
    start: WallTime,
    sleeps: Vec<Duration>,
    /// Signal to raise when the clock reaches the instant.
    stop: Option<(Duration, StopSignal)>,
}

fn millis(duration: Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}

/// A clock whose waits are recorded and pass at once. Clones share the time.
#[derive(Debug, Clone, Default)]
pub struct FakeClock {
    state: Arc<Mutex<ClockState>>,
}

impl FakeClock {
    /// A clock at zero, at the Unix epoch in UTC.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Lets time pass without a sleep.
    pub fn advance(&self, duration: Duration) {
        let mut state = lock(&self.state);
        state.now = state.now.saturating_add(duration);
        if let Some((at, signal)) = &state.stop
            && *at <= state.now
        {
            signal.stop();
        }
    }

    /// Raises `signal` when the clock reaches `instant`; a wait on it ends
    /// there. One instant at a time.
    pub fn stop_at(&self, instant: Duration, signal: &StopSignal) {
        lock(&self.state).stop = Some((instant, signal.clone()));
        self.advance(Duration::ZERO);
    }

    /// Sets the date and time of day of the present instant.
    pub fn set_wall_time(&self, wall: WallTime) {
        let mut state = lock(&self.state);
        let unix_millis = wall.unix_millis.saturating_sub(millis(state.now));
        state.start = WallTime {
            unix_millis,
            ..wall
        };
    }

    /// The sleeps and waits asked for, in order, whole even if interrupted.
    #[must_use]
    pub fn sleeps(&self) -> Vec<Duration> {
        lock(&self.state).sleeps.clone()
    }
}

impl Clock for FakeClock {
    fn now(&self) -> Duration {
        lock(&self.state).now
    }

    fn wall_time(&self) -> WallTime {
        let state = lock(&self.state);
        let unix_millis = state.start.unix_millis.saturating_add(millis(state.now));
        WallTime {
            unix_millis,
            ..state.start
        }
    }

    fn sleep(&self, duration: Duration) {
        lock(&self.state).sleeps.push(duration);
        self.advance(duration);
    }

    fn wait(&self, duration: Duration, stop: &StopSignal) -> bool {
        let passing = {
            let mut state = lock(&self.state);
            state.sleeps.push(duration);
            match &state.stop {
                Some((at, signal)) if signal.same(stop) => {
                    duration.min(at.saturating_sub(state.now))
                }
                _ => duration,
            }
        };
        if stop.is_stopped() {
            return false;
        }
        self.advance(passing);
        !stop.is_stopped()
    }
}
