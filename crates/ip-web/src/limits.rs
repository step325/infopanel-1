use std::time::{Duration, Instant};

/// A bound longer than this is no bound: no clock overflows on it.
const LONGEST: Duration = Duration::from_secs(24 * 60 * 60);

/// The instant at which a bound of [`Limits`] runs out, from now.
pub(crate) fn deadline(bound: Duration) -> Instant {
    let now = Instant::now();
    now.checked_add(bound.min(LONGEST)).unwrap_or(now)
}

/// Bounds that keep a careless or hostile client from using up the program.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// Connections served at once; the next one is refused.
    pub max_connections: usize,
    /// Time for a whole request to arrive, and for an idle connection to live.
    pub request_timeout: Duration,
    /// Time for a whole response to leave.
    pub write_timeout: Duration,
    /// Time [`crate::Server::stop`] waits for the calls in progress before leaving
    /// them behind.
    pub stop_grace: Duration,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_connections: 64,
            request_timeout: Duration::from_secs(10),
            write_timeout: Duration::from_secs(30),
            stop_grace: Duration::from_secs(5),
        }
    }
}
