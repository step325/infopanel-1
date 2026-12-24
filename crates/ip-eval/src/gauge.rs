//! Which images a gauge shows (`GaugeDisplayItem.EvaluateImageFrame`).

use std::time::Duration;

use ip_dotnet::math::{round_even, to_i32};
use ip_model::{GaugeImage, GaugeItem, ImageItem, SensorValueType};
use ip_sensors::Snapshot;

use crate::reading::{find, selected};

/// The step the C# takes on the first frame of a moving gauge.
const FIRST_STEP: f64 = 1.0 / 60.0;

/// Where a gauge is, kept by the caller between frames. Everything that draws the same
/// item shares one, as in the C#.
#[derive(Debug, Clone, Default)]
pub struct GaugeState {
    index: f64,
    updated: Option<Duration>,
}

impl GaugeState {
    /// The image nearest to the needle (`CurrentImage`), which gives a gauge without a
    /// size of its own the one it is selected by.
    pub fn current(&self) -> usize {
        usize::try_from(to_i32(round_even(self.index))).unwrap_or(0)
    }
}

/// The image to draw and, between two of them, the next one faded over it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GaugeFrame<'a> {
    /// Drawn first. Its scale is that of the gauge.
    pub image: &'a ImageItem,
    /// Drawn over it with this opacity.
    pub next: Option<(&'a ImageItem, f32)>,
}

/// Seconds since the last frame, counted in the 100 ns ticks of .NET.
fn elapsed(state: &mut GaugeState, now: Duration, speed: f64) -> f64 {
    let seconds = match state.updated {
        Some(then) => (now.saturating_sub(then).as_nanos() / 100) as f64 / 1e7,
        None if speed > 0.0 => FIRST_STEP,
        None => 0.0,
    };
    state.updated = Some(now);
    seconds
}

/// Moves the index towards `target`, at most `speed` images per second.
fn advance(state: &mut GaugeState, target: usize, last: usize, now: Duration, speed: f64) {
    let seconds = elapsed(state, now, speed);
    let target = target as f64;
    if speed > 0.0 && seconds > 0.0 {
        let step = speed * seconds;
        let distance = target - state.index;
        if distance.abs() <= step {
            state.index = target;
        } else {
            state.index += step.copysign(distance);
        }
        state.index = state.index.clamp(0.0, last as f64);
    } else {
        state.index = target;
    }
}

/// The images of the gauge for the current value; `None` for a gauge without images.
pub fn gauge_frame<'a>(
    item: &'a GaugeItem,
    snapshot: &Snapshot,
    now: Duration,
    state: &mut GaugeState,
) -> Option<GaugeFrame<'a>> {
    let images: Vec<&ImageItem> = item
        .images
        .iter()
        .filter_map(|image| match image {
            GaugeImage::Image(image) => Some(image),
            GaugeImage::Opaque(_) => None,
        })
        .collect();
    let first = GaugeFrame {
        image: *images.first()?,
        next: None,
    };
    let last = images.len() - 1;
    let Some(reading) = find(&item.binding, snapshot).filter(|_| last > 0) else {
        return Some(first);
    };
    let value = selected(reading, &SensorValueType::Now);
    let percent = (value - item.min_value) / (item.max_value - item.min_value) * 100.0;
    let step = 100.0 / last as f64;
    // A NaN or an infinity becomes the most negative int, hence the first image.
    let target = usize::try_from(to_i32(round_even(percent / step))).unwrap_or(0);
    advance(state, target.min(last), last, now, item.animation_speed);
    let low = (state.index.floor() as usize).min(last);
    let high = (state.index.ceil() as usize).min(last);
    let blend = (state.index - low as f64) as f32;
    Some(GaugeFrame {
        image: images[low],
        next: (high != low).then(|| (images[high], blend)),
    })
}
