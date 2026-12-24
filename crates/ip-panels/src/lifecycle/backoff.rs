//! Growing waits between attempts.

use std::time::Duration;

/// A wait when the list of delays is empty, so that a failing panel never spins.
const FALLBACK: Duration = Duration::from_secs(1);

pub(super) struct Backoff<'a> {
    delays: &'a [Duration],
    failures: usize,
}

impl<'a> Backoff<'a> {
    pub fn new(delays: &'a [Duration]) -> Self {
        let failures = 0;
        Self { delays, failures }
    }

    /// The wait after one more failure.
    pub fn next_delay(&mut self) -> Duration {
        let delay = self.delays.get(self.failures).or(self.delays.last());
        self.failures = self.failures.saturating_add(1);
        delay.copied().unwrap_or(FALLBACK)
    }

    /// The panel works again.
    pub fn reset(&mut self) {
        self.failures = 0;
    }
}
