//! The schedule of one frame rate (`FramePacer` of the Linux port): slots fall every
//! interval from the first one, so that the time spent drawing does not add to it.

use std::time::Duration;

#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Pacer {
    next: Option<Duration>,
}

fn interval(frames_per_second: u32) -> Duration {
    Duration::from_secs(1) / frames_per_second.max(1)
}

impl Pacer {
    pub(super) fn is_due(&self, now: Duration) -> bool {
        self.next.is_none_or(|next| now >= next)
    }

    /// How long until the slot.
    pub(super) fn remaining(&self, now: Duration) -> Duration {
        self.next.unwrap_or(now).saturating_sub(now)
    }

    /// Takes the slot that is due at `now`. A loop more than one interval behind starts
    /// again from `now` instead of catching up.
    pub(super) fn take(&mut self, now: Duration, frames_per_second: u32) {
        let interval = interval(frames_per_second);
        let next = self.next.unwrap_or(now) + interval;
        let behind = now.saturating_sub(next) >= interval;
        self.next = Some(if behind { now + interval } else { next });
    }

    /// Brings the slot forward when a faster rate makes it too far away.
    pub(super) fn hasten(&mut self, now: Duration, frames_per_second: u32) {
        let latest = now + interval(frames_per_second);
        self.next = self.next.map(|next| next.min(latest));
    }
}
