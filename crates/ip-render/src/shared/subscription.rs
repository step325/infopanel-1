//! One consumer of the frames of a profile: a window, a panel or a request of the web
//! page.

use std::time::Duration;

use ip_model::Guid;

use super::pacer::Pacer;
use super::{NumberedFrame, SharedFrames};

/// Unchanged frames are still delivered this often, unless the consumer says otherwise:
/// panels want to hear from the program.
const HEARTBEAT: Duration = Duration::from_secs(1);

/// While it lives its profile is drawn at least at its rate.
pub struct Subscription {
    frames: SharedFrames,
    profile: Guid,
    consumer: u64,
    frames_per_second: u32,
    pacer: Pacer,
    heartbeat: Duration,
    /// Number and time of the last delivery.
    delivered: Option<(u64, Duration)>,
    /// An overlay window, which sees the band.
    window: bool,
}

impl Subscription {
    pub(super) fn new(frames: SharedFrames, profile: Guid, consumer: u64, rate: u32) -> Self {
        Self {
            frames,
            profile,
            consumer,
            frames_per_second: rate,
            pacer: Pacer::default(),
            heartbeat: HEARTBEAT,
            delivered: None,
            window: false,
        }
    }

    pub(super) fn of_window(mut self) -> Self {
        self.window = true;
        self
    }

    /// Changes the rate of this consumer, from its next delivery on.
    pub fn set_rate(&mut self, frames_per_second: u32) {
        self.frames_per_second = frames_per_second;
        self.pacer = Pacer::default();
        self.frames
            .set_rate(self.profile, self.consumer, frames_per_second);
    }

    /// How often an unchanged frame is delivered again; zero to get one at every slot.
    pub fn set_heartbeat(&mut self, heartbeat: Duration) {
        self.heartbeat = heartbeat;
    }

    /// The newest frame, whatever the pace.
    pub fn latest(&self) -> Option<NumberedFrame> {
        self.frames.latest(self.profile, self.window)
    }

    /// The frame to send at `now`: none before the slot of this consumer, and none when
    /// it already has this one and the heartbeat is not due. The slot is taken only by
    /// a delivery, so a frame that comes late is not held for a whole interval.
    pub fn poll(&mut self, now: Duration) -> Option<NumberedFrame> {
        if !self.pacer.is_due(now) {
            return None;
        }
        let latest = self.latest()?;
        let had = self.delivered.is_some_and(|(number, at)| {
            number == latest.number && now.saturating_sub(at) < self.heartbeat
        });
        if had {
            return None;
        }
        self.pacer.take(now, self.frames_per_second);
        self.delivered = Some((latest.number, now));
        Some(latest)
    }

    /// Blocks until there is a frame numbered above `than`, 0 for any, for a request
    /// that wants a picture now. `None` when `timeout` passes first.
    pub fn wait_newer(&self, than: u64, timeout: Duration) -> Option<NumberedFrame> {
        self.frames.wait_newer(self.profile, than, timeout)
    }
}

impl Drop for Subscription {
    fn drop(&mut self) {
        self.frames.unsubscribe(self.profile, self.consumer);
    }
}
