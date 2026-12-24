//! The bar and the donut: one value between the ends of a scale.

use ip_dotnet::math::{round_away, to_i32};
use ip_model::{BarItem, ChartProperties, DonutItem, SensorValueType};

use crate::chart::{ChartFrame, Level, fraction};
use crate::motion::ChartMotion;
use crate::reading::{find, selected};

/// What a bar draws.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BarValue<'a> {
    /// Filled pixels along the longer side, before the inset of the frame; 0 draws only
    /// the background and the frame.
    pub length: f64,
    /// Color of the fill, by the threshold the reading has reached: the text the item
    /// holds, which may lack the `#`.
    pub color: &'a str,
}

fn scale_of(
    chart: &ChartProperties,
    samples: &[f64],
    frame: &ChartFrame<'_>,
    motion: &mut ChartMotion,
) -> (f64, f64) {
    let user = (f64::from(chart.min_value), f64::from(chart.max_value));
    motion.range(samples, user, chart.auto_value, frame.now)
}

/// The bar shows the current reading, 0 without one, and moves towards it.
pub fn bar_value<'a>(
    item: &'a BarItem,
    frame: &ChartFrame<'_>,
    motion: &mut ChartMotion,
) -> BarValue<'a> {
    let chart = &item.chart;
    let samples = frame.samples(&item.binding);
    let range = scale_of(chart, &samples, frame, motion);
    let reading = find(&item.binding, frame.snapshot);
    let now = reading.map_or(0.0, |reading| selected(reading, &SensorValueType::Now));
    let longer = f64::from(chart.width.max(chart.height));
    let target = round_away(fraction(now, range) * longer);
    let length = motion.approach(target, frame.cycles(), frame.now);
    let color = match Level::of(chart, now) {
        Level::Base => &chart.color,
        Level::First => &chart.threshold_color,
        Level::Second => &chart.threshold2_color,
    };
    BarValue { length, color }
}

/// The percentage of the donut, from the last sample and in whole steps; `None` while
/// there is no sample, when nothing is drawn. Thresholds do not apply.
pub fn donut_value(
    item: &DonutItem,
    frame: &ChartFrame<'_>,
    motion: &mut ChartMotion,
) -> Option<i32> {
    let samples = frame.samples(&item.binding);
    let last = *samples.last()?;
    let range = scale_of(&item.chart, &samples, frame, motion);
    let target = fraction(last, range) * 100.0;
    Some(to_i32(motion.approach(target, frame.cycles(), frame.now)))
}
