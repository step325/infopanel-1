//! How often frames leave, and the figures shown to the user
//! (`Utils/FpsCounter.cs`).

use std::collections::VecDeque;
use std::time::Duration;

const UPDATE_EVERY: Duration = Duration::from_millis(500);

/// The period rule of one family.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cadence {
    /// Share of the mean send time that the period cannot go below: 90 for
    /// BeadaPanel, 100 for Turing USB.
    pub send_time_percent: u32,
}

impl Cadence {
    /// The time from one frame to the next: that of the target rate, or longer
    /// if the panel is slower. A target of zero counts as one.
    #[must_use]
    pub fn period(self, target_fps: u32, frame_time: Duration) -> Duration {
        let target = Duration::from_millis(u64::from(1000 / target_fps.max(1)));
        let share = f64::from(self.send_time_percent) / 100.0;
        // Whole milliseconds, truncated as the C# does.
        let paced = (frame_time.as_millis() as f64 * share) as u64;
        target.max(Duration::from_millis(paced))
    }
}

/// Frames per second over half seconds, and the mean time of the last sends.
#[derive(Debug, Clone)]
pub struct FpsCounter {
    max: u32,
    since: Duration,
    count: u32,
    rate: u32,
    times: VecDeque<u128>,
}

impl FpsCounter {
    /// A counter started at `now`, keeping `max` send times and never showing
    /// more than `max` frames per second.
    #[must_use]
    pub fn new(max: u32, now: Duration) -> Self {
        Self {
            max: max.max(1),
            since: now,
            count: 0,
            rate: 0,
            times: VecDeque::new(),
        }
    }

    /// Counts a frame sent by `now` in `took`.
    pub fn record(&mut self, now: Duration, took: Duration) {
        self.count += 1;
        let elapsed = now.saturating_sub(self.since);
        if elapsed >= UPDATE_EVERY {
            let rate = (f64::from(self.count) / elapsed.as_secs_f64()) as u32;
            self.rate = rate.clamp(1, self.max);
            self.count = 0;
            self.since = now;
        }
        self.times.push_back(took.as_millis());
        if self.times.len() > self.max as usize {
            self.times.pop_front();
        }
    }

    /// The rate of the last full half second; zero before the first.
    #[must_use]
    pub fn frames_per_second(&self) -> u32 {
        self.rate
    }

    /// The mean of the last send times, in whole milliseconds.
    #[must_use]
    pub fn frame_time(&self) -> Duration {
        let sum: u128 = self.times.iter().sum();
        let mean = sum.checked_div(self.times.len() as u128).unwrap_or(0);
        Duration::from_millis(u64::try_from(mean).unwrap_or(u64::MAX))
    }
}
