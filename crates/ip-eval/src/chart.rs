//! What the graph, the bar and the donut share (`GraphDraw.cs`).

use std::time::Duration;

use ip_model::{ChartProperties, SensorBinding};
use ip_sensors::{History, Snapshot};

use crate::reading::sensor_id;

/// What the charts of a frame read besides their own settings.
#[derive(Debug, Clone, Copy)]
pub struct ChartFrame<'a> {
    /// The readings of the frame.
    pub snapshot: &'a Snapshot,
    /// The samples; the caller calls [`History::sample_if_due`] before each frame.
    pub history: &'a History,
    /// Time from any fixed, monotonic origin.
    pub now: Duration,
    /// The `TargetFrameRate` setting, which sets the pace of the animations.
    pub frame_rate: i32,
    /// A still picture: values are shown at once.
    pub preview: bool,
}

impl ChartFrame<'_> {
    /// The samples of the sensor, oldest first; the first call starts collecting them.
    pub(crate) fn samples(&self, binding: &SensorBinding) -> Vec<f64> {
        let id = sensor_id(binding);
        id.map_or_else(Vec::new, |id| self.history.series(&id))
    }

    /// Frames an animation takes to reach its value: three seconds of them.
    pub(crate) fn cycles(&self) -> i32 {
        if self.preview {
            0
        } else {
            self.frame_rate.saturating_mul(3)
        }
    }
}

/// Which threshold a value has reached.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// Below both: the color of the chart.
    Base,
    /// At or above `Threshold`.
    First,
    /// At or above `Threshold2`, which wins.
    Second,
}

impl Level {
    pub(crate) fn of(chart: &ChartProperties, value: f64) -> Self {
        let reached = |threshold: Option<f64>| threshold.is_some_and(|t| value >= t);
        if reached(chart.threshold2) {
            Self::Second
        } else if reached(chart.threshold) {
            Self::First
        } else {
            Self::Base
        }
    }
}

/// Where a value is between the ends of the scale, 0 to 1; 0 for an empty scale or a
/// value that is not a number.
pub(crate) fn fraction(value: f64, (min, max): (f64, f64)) -> f64 {
    let span = max - min;
    if span <= 0.0 {
        return 0.0;
    }
    let fraction = (value - min) / span;
    if fraction.is_nan() {
        0.0
    } else {
        fraction.clamp(0.0, 1.0)
    }
}
