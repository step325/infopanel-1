//! Sample history for graphs, bars and donuts (InfoPanel/Drawing/GraphDraw.cs).

use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use crate::{Reading, SensorId, SensorSource, Snapshot};

/// Most samples kept for one sensor.
pub const CAPACITY: usize = 4096;

/// Default of the `TargetGraphUpdateRate` setting.
pub const DEFAULT_INTERVAL: Duration = Duration::from_millis(1000);

#[derive(Debug)]
struct State {
    interval: Duration,
    sampled_at: Duration,
    series: HashMap<SensorId, VecDeque<f64>>,
}

/// Thread safe history of the current values, sampled when something is drawn.
///
/// Times are measured from any fixed, monotonic origin chosen by the caller.
#[derive(Debug)]
pub struct History {
    state: Mutex<State>,
}

impl History {
    /// An empty history that samples no more often than `interval`.
    pub fn new(interval: Duration) -> Self {
        let state = State {
            interval,
            sampled_at: Duration::ZERO,
            series: HashMap::new(),
        };
        Self {
            state: Mutex::new(state),
        }
    }

    /// Changes the sampling interval.
    pub fn set_interval(&self, interval: Duration) {
        self.lock().interval = interval;
    }

    /// Adds one sample to every series if more than the interval has passed, and tells
    /// whether it did. Call it before reading a series while drawing.
    pub fn sample_if_due(&self, now: Duration, snapshot: &Snapshot) -> bool {
        let mut state = self.lock();
        // Whole milliseconds, like Stopwatch.ElapsedMilliseconds.
        if now.saturating_sub(state.sampled_at).as_millis() <= state.interval.as_millis() {
            return false;
        }
        for (id, samples) in &mut state.series {
            if let Some(value) = sample_of(id, snapshot) {
                samples.push_back(value);
                if samples.len() > CAPACITY {
                    samples.pop_front();
                }
            }
        }
        state.sampled_at = now;
        true
    }

    /// The samples of a sensor, oldest first. The first call starts the series, empty.
    pub fn series(&self, id: &SensorId) -> Vec<f64> {
        let mut state = self.lock();
        let samples = state.series.entry(id.clone()).or_default();
        samples.iter().copied().collect()
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A missing HWiNFO or Libre sensor counts as 0; a plugin without a number adds nothing,
/// and so does hwmon, as in the Linux port.
fn sample_of(id: &SensorId, snapshot: &Snapshot) -> Option<f64> {
    let current = snapshot.get(id).and_then(Reading::now);
    match id.source() {
        SensorSource::HwInfo | SensorSource::Libre => Some(current.unwrap_or(0.0)),
        SensorSource::Plugin | SensorSource::Hwmon => current,
    }
}
