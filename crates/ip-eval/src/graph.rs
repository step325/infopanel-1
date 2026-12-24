//! The samples of a line graph or a histogram, as heights in pixels.

use ip_dotnet::math::round_away;
use ip_model::{GraphItem, GraphType};

use crate::chart::{ChartFrame, Level};
use crate::motion::ChartMotion;

/// One sample to draw.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GraphPoint {
    /// Whole pixels above the bottom of the scale: for a line out of the height less its
    /// thickness, for a column out of the height less 3.
    pub height: f64,
    /// The threshold the sample has reached.
    pub level: Level,
}

/// What a graph draws.
#[derive(Debug, Clone, PartialEq)]
pub struct GraphValues {
    /// The samples that fit, oldest first: the first one is drawn at the right.
    pub points: Vec<GraphPoint>,
    /// A threshold is set: the graph is drawn in runs of the same level.
    pub by_level: bool,
}

/// How many samples fit in the width.
fn fitting(item: &GraphItem) -> usize {
    let width = item.chart.width;
    let step = item.step.max(1);
    let histogram = item.graph_type == GraphType::Histogram;
    let pitch = if histogram {
        item.thickness.saturating_add(step).saturating_add(2)
    } else {
        step
    };
    let whole = width.checked_div(pitch).unwrap_or(0);
    let exact = whole.wrapping_mul(item.step) == width;
    let extra = match (histogram, exact) {
        (false, false) => 2,
        (false, true) | (true, false) => 1,
        (true, true) => 0,
    };
    usize::try_from(whole.saturating_add(extra)).unwrap_or(0)
}

fn line_height(item: &GraphItem, value: f64, (min, max): (f64, f64)) -> f64 {
    // The C# cuts at the maximum, not at the span: the curve of a scale that does not
    // start at 0 is flattened or leaves the box. Kept, as profiles look that way.
    let above = (value - min).max(0.0).min(max);
    let span = max - min;
    let part = if span <= 0.0 { 0.0 } else { above / span };
    let drawable = f64::from(item.chart.height as f32 - item.thickness as f32);
    round_away(part * drawable)
}

fn column_height(item: &GraphItem, value: f64, (min, max): (f64, f64)) -> f64 {
    let span = max - min;
    // The C# throws on a negative maximum and loses the frame.
    if span <= 0.0 || max < 0.0 {
        return 0.0;
    }
    let drawable = f64::from((item.chart.height as f32 - 3.0).max(1.0));
    let height = round_away((value - min).clamp(0.0, max) / span * drawable);
    if height.is_nan() { 0.0 } else { height }
}

/// The samples of the graph; `None` while there is none, when the C# draws nothing at
/// all, not even the background.
pub fn graph_values(
    item: &GraphItem,
    frame: &ChartFrame<'_>,
    motion: &mut ChartMotion,
) -> Option<GraphValues> {
    let samples = frame.samples(&item.binding);
    if samples.is_empty() {
        return None;
    }
    let chart = &item.chart;
    let window = &samples[samples.len() - fitting(item).min(samples.len())..];
    let user = (f64::from(chart.min_value), f64::from(chart.max_value));
    let range = motion.range(window, user, chart.auto_value, frame.now);
    let height = if item.graph_type == GraphType::Histogram {
        column_height
    } else {
        line_height
    };
    let point = |&value: &f64| GraphPoint {
        height: height(item, value, range),
        level: Level::of(chart, value),
    };
    Some(GraphValues {
        points: window.iter().map(point).collect(),
        by_level: chart.threshold.is_some() || chart.threshold2.is_some(),
    })
}
