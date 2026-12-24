//! The deadline every transport operation takes.

use std::time::Duration;

/// How long one transport operation may last. Never zero, which some USB
/// libraries read as "wait for ever", and never more than [`Timeout::MAX`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Timeout(u32);

impl Timeout {
    /// The longest deadline: one minute, six times the longest of the C#.
    pub const MAX: Self = Self(60_000);

    /// A deadline in milliseconds, brought into 1 ms ..= [`Timeout::MAX`].
    #[must_use]
    pub const fn from_millis(millis: u32) -> Self {
        if millis == 0 {
            Self(1)
        } else if millis > Self::MAX.0 {
            Self::MAX
        } else {
            Self(millis)
        }
    }

    /// The deadline in milliseconds.
    #[must_use]
    pub const fn as_millis(self) -> u32 {
        self.0
    }

    /// The deadline as a duration.
    #[must_use]
    pub const fn as_duration(self) -> Duration {
        Duration::from_millis(self.0 as u64)
    }
}
