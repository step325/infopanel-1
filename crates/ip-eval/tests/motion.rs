//! The animations of the charts where no oracle reaches: time passing and bad numbers.
//! All deduced from `GraphDraw.cs`.

mod common;

use std::time::Duration;

use common::{binding, measure, publish};
use ip_eval::{ChartFrame, ChartMotion, bar_value, donut_value};
use ip_model::{BarItem, DonutItem};
use ip_sensors::{History, Snapshot};

fn frame<'a>(
    snapshot: &'a Snapshot,
    history: &'a History,
    seconds: u64,
    preview: bool,
) -> ChartFrame<'a> {
    ChartFrame {
        snapshot,
        history,
        now: Duration::from_secs(seconds),
        frame_rate: 15,
        preview,
    }
}

fn bar() -> BarItem {
    let mut item = BarItem {
        binding: binding("hwinfo"),
        ..BarItem::default()
    };
    (item.chart.width, item.chart.height) = (100, 10);
    item
}

fn value(now: f64) -> std::sync::Arc<Snapshot> {
    publish("hwinfo", "", Some(measure(0.0, 0.0, None, now)))
}

/// The C# keeps the last shown value 5 seconds; after that it starts again from 0.
#[test]
fn a_bar_left_alone_starts_again_from_zero() {
    let (history, item) = (History::new(Duration::from_secs(1)), bar());
    let full = value(100.0);
    let mut motion = ChartMotion::default();
    let first = bar_value(&item, &frame(&full, &history, 0, false), &mut motion).length;
    let second = bar_value(&item, &frame(&full, &history, 4, false), &mut motion).length;
    assert!(first < second, "{first} {second}");
    let late = bar_value(&item, &frame(&full, &history, 9, false), &mut motion).length;
    assert!((late - first).abs() < 1e-9, "{late} {first}");
    // The entry of the C# caches is gone once nothing in it is alive.
    let at = Duration::from_secs;
    assert!(!motion.is_forgotten(at(13)));
    assert!(motion.is_forgotten(at(14)));
    let mut scaled = bar();
    scaled.chart.auto_value = true;
    let samples = History::new(Duration::ZERO);
    samples.series(&ip_eval::sensor_id(&scaled.binding).unwrap());
    samples.sample_if_due(at(1), &full);
    bar_value(&scaled, &frame(&full, &samples, 14, false), &mut motion);
    assert!(!motion.is_forgotten(at(43)), "the scale lasts 30 seconds");
    assert!(motion.is_forgotten(at(44)));
}

#[test]
fn a_preview_shows_the_value_at_once() {
    let (history, item) = (History::new(Duration::from_secs(1)), bar());
    let mut motion = ChartMotion::default();
    let shown = bar_value(&item, &frame(&value(40.0), &history, 0, true), &mut motion);
    assert!((shown.length - 40.0).abs() < 1e-9);
}

/// In .NET a NaN would stay in the animation for ever.
#[test]
fn a_reading_that_is_not_a_number_counts_as_zero() {
    let (history, item) = (History::new(Duration::from_secs(1)), bar());
    let mut motion = ChartMotion::default();
    let lost = bar_value(
        &item,
        &frame(&value(f64::NAN), &history, 0, false),
        &mut motion,
    );
    assert!(lost.length.abs() < 1e-9);
    let back = bar_value(
        &item,
        &frame(&value(100.0), &history, 1, false),
        &mut motion,
    );
    assert!(back.length > 0.0);
}

/// An automatic scale learnt from a NaN must not stay NaN, and a minimum above the
/// maximum must not panic.
#[test]
fn a_donut_survives_bad_samples_and_bad_limits() {
    let history = History::new(Duration::from_secs(1));
    let mut item = DonutItem {
        binding: binding("hwinfo"),
        ..DonutItem::default()
    };
    item.chart.auto_value = true;
    let mut motion = ChartMotion::default();
    for (k, now) in [0.0, f64::NAN, 10.0, 90.0].into_iter().enumerate() {
        let snapshot = value(now);
        let seconds = 2 * k as u64;
        history.sample_if_due(Duration::from_secs(seconds), &snapshot);
        donut_value(
            &item,
            &frame(&snapshot, &history, seconds, true),
            &mut motion,
        );
    }
    let last = donut_value(&item, &frame(&value(90.0), &history, 7, true), &mut motion);
    // The scale learnt from 10 and 90 after the NaN: 0.975 to 99.025.
    assert_eq!(last, Some(90));
    item.chart.auto_value = false;
    (item.chart.min_value, item.chart.max_value) = (10, -10);
    let flat = donut_value(&item, &frame(&value(90.0), &history, 8, true), &mut motion);
    assert_eq!(flat, Some(0));
}
