//! Time as the drivers see it, so that waits and timestamps can be tested.

use std::time::Duration;

use crate::StopSignal;

/// The date and time of day, for the packets that carry them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WallTime {
    /// Milliseconds since 1970-01-01 00:00 UTC.
    pub unix_millis: u64,
    /// Local time minus UTC, in seconds.
    pub utc_offset_seconds: i32,
}

/// The time source of the drivers.
pub trait Clock: Send + Sync {
    /// Monotonic time since a fixed but arbitrary instant.
    fn now(&self) -> Duration;

    /// The current date and time of day.
    fn wall_time(&self) -> WallTime;

    /// Waits for `duration`; for pauses too short to interrupt.
    fn sleep(&self, duration: Duration);

    /// Waits for `duration` or until `stop` is raised, whichever comes first:
    /// true when the whole duration passed, false when the stop did. A real
    /// clock returns `!stop.wait_timeout(duration)`.
    fn wait(&self, duration: Duration, stop: &StopSignal) -> bool;
}
