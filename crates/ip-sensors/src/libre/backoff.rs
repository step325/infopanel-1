//! How often a helper that keeps failing is started again.

use std::time::Duration;

/// The limits of the restarts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RestartPolicy {
    /// Wait before the first restart; each following one doubles it.
    pub first_delay: Duration,
    /// Restarts after which the helper is given up.
    pub max_restarts: u32,
    /// A run at least this long forgets the earlier failures.
    pub healthy_after: Duration,
}

impl Default for RestartPolicy {
    fn default() -> Self {
        Self {
            first_delay: Duration::from_secs(2),
            max_restarts: 5,
            healthy_after: Duration::from_secs(600),
        }
    }
}

/// The restarts made since the last healthy run.
#[derive(Debug)]
pub struct Backoff {
    policy: RestartPolicy,
    failures: u32,
}

impl Backoff {
    /// No failure yet.
    pub fn new(policy: RestartPolicy) -> Self {
        Self {
            policy,
            failures: 0,
        }
    }

    /// A run that lasted `ran_for` has failed: how long to wait before the next one, or
    /// `None` to give up.
    pub fn after_run(&mut self, ran_for: Duration) -> Option<Duration> {
        if ran_for >= self.policy.healthy_after {
            self.failures = 0;
        }
        if self.failures >= self.policy.max_restarts {
            return None;
        }
        let factor = 2_u32.saturating_pow(self.failures);
        self.failures += 1;
        Some(self.policy.first_delay.saturating_mul(factor))
    }
}
