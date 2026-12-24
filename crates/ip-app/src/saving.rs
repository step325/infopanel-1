//! The wait between the last change and the save (`Debouncer`), with longer ones after
//! a save that fails.

use std::time::{Duration, Instant};

/// From the last change to the save (`ConfigModel`, `PIANO.md`).
pub(crate) const SAVE_DELAY: Duration = Duration::from_millis(500);
/// The longest wait between two tries of a save that fails.
const RETRY_LIMIT: Duration = Duration::from_secs(60);

/// One file that is to be saved, or not.
#[derive(Debug, Default)]
pub(crate) struct Debounce {
    due: Option<Instant>,
    /// The wait before the latest try of a save that failed; zero after one that did
    /// not.
    retry_in: Duration,
}

impl Debounce {
    /// Something changed at `now`.
    pub(crate) fn touch(&mut self, now: Instant) {
        self.due = Some(now + SAVE_DELAY);
    }

    /// There is a change not saved yet.
    pub(crate) fn pending(&self) -> bool {
        self.due.is_some()
    }

    /// How long until the save; zero once it is due, `None` when there is none.
    pub(crate) fn wait(&self, now: Instant) -> Option<Duration> {
        self.due.map(|at| at.saturating_duration_since(now))
    }

    /// Whether to save at `now`.
    pub(crate) fn is_due(&self, now: Instant) -> bool {
        self.wait(now).is_some_and(|wait| wait.is_zero())
    }

    /// The save was done.
    pub(crate) fn saved(&mut self) {
        *self = Self::default();
    }

    /// The save failed: it is due again, later each time.
    pub(crate) fn failed(&mut self, now: Instant) {
        self.retry_in = (self.retry_in * 2).clamp(SAVE_DELAY * 2, RETRY_LIMIT);
        self.due = Some(now + self.retry_in);
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::{Debounce, RETRY_LIMIT, SAVE_DELAY};

    #[test]
    fn a_save_follows_the_last_change_by_the_delay() {
        let start = Instant::now();
        let mut saving = Debounce::default();
        assert!(!saving.pending() && !saving.is_due(start));
        saving.touch(start);
        let later = start + SAVE_DELAY / 2;
        saving.touch(later);
        assert!(
            !saving.is_due(start + SAVE_DELAY),
            "counted from the last one"
        );
        assert!(saving.is_due(later + SAVE_DELAY));
        saving.saved();
        assert!(!saving.pending());
    }

    #[test]
    fn a_failed_save_waits_longer_each_time_up_to_a_limit() {
        let now = Instant::now();
        let mut saving = Debounce::default();
        saving.touch(now);
        let mut waits = Vec::new();
        for _ in 0..10 {
            saving.failed(now);
            waits.push(saving.wait(now).unwrap_or_default());
        }
        let first: [Duration; 3] = [SAVE_DELAY * 2, SAVE_DELAY * 4, SAVE_DELAY * 8];
        assert_eq!(waits[..3], first);
        assert_eq!(waits[9], RETRY_LIMIT);
        saving.saved();
        saving.failed(now);
        assert_eq!(saving.wait(now), Some(SAVE_DELAY * 2));
    }
}
