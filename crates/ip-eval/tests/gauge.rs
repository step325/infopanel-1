//! The image of a gauge and the visibility of a sensor image, against the original
//! methods (`tools/oracle/eval`, observed).
#![allow(clippy::unwrap_used)]

mod common;

use std::time::Duration;

use common::{Row, binding, measure, number, publish, rows};
use ip_eval::{GaugeState, gauge_frame, sensor_image_visible};
use ip_model::{GaugeImage, GaugeItem, ImageItem, SensorImageItem, SensorValueType};
use ip_sensors::Value;

const GAUGE: &str = include_str!("data/gauge.tsv");
const SHOWN: &str = include_str!("data/sensor_image.tsv");

fn gauge(row: &Row<'_>) -> GaugeItem {
    let image = |i: i32| {
        let mut image = ImageItem::default();
        image.base.name = i.to_string();
        GaugeImage::Image(image)
    };
    GaugeItem {
        binding: binding("hwinfo"),
        min_value: row.number("min"),
        max_value: row.number("max"),
        animation_speed: row.number("speed"),
        images: (0..row.int("images")).map(image).collect(),
        ..GaugeItem::default()
    }
}

#[test]
fn gauges_move_like_the_original() {
    for (case, row) in rows(GAUGE).iter().enumerate() {
        let item = gauge(row);
        let mut state = GaugeState::default();
        let mut now = Duration::from_secs(100);
        let frames: Vec<&str> = row.text("frames").split(';').collect();
        for (k, step) in row.text("steps").split(' ').enumerate() {
            let (millis, value) = step.split_once(':').unwrap();
            now += Duration::from_millis(millis.parse().unwrap());
            let value = (!value.is_empty()).then(|| measure(0.0, 0.0, None, number(value)));
            let snapshot = publish("hwinfo", "", value);
            let got = match gauge_frame(&item, &snapshot, now, &mut state) {
                None => "-".to_owned(),
                Some(frame) => match frame.next {
                    None => frame.image.base.name.clone(),
                    Some((next, blend)) => {
                        format!("{},{},{blend}", frame.image.base.name, next.base.name)
                    }
                },
            };
            let (got, expected) = (rounded(&got), rounded(frames[k]));
            assert_eq!(got, expected, "case {case} step {k}");
        }
    }
}

/// The two images and the blend, the latter as the `f32` it is.
fn rounded(frame: &str) -> String {
    let mut parts: Vec<String> = frame.split(',').map(str::to_owned).collect();
    if let Some(blend) = parts.get_mut(2) {
        *blend = blend.parse::<f32>().unwrap().to_bits().to_string();
    }
    parts.join(",")
}

#[test]
fn sensor_images_show_like_the_original() {
    for row in rows(SHOWN) {
        let source = if row.text("kind") == "text" {
            "plugin"
        } else {
            "hwinfo"
        };
        let value = match row.text("kind") {
            "none" => None,
            "text" => Some(Value::Text("50".into())),
            _ => Some(measure(
                row.number("min"),
                row.number("max"),
                Some(row.number("avg")),
                row.number("now"),
            )),
        };
        let mut binding = binding(source);
        binding.value_type = match row.int("value_type") {
            1 => SensorValueType::Min,
            2 => SensorValueType::Max,
            3 => SensorValueType::Average,
            _ => SensorValueType::Now,
        };
        let item = SensorImageItem {
            binding,
            threshold1: row.number("threshold1"),
            threshold2: row.number("threshold2"),
            ..SensorImageItem::default()
        };
        let got = sensor_image_visible(&item, &publish(source, "", value));
        assert_eq!(
            got,
            row.flag("shown"),
            "{} {}",
            row.text("kind"),
            row.text("value_type")
        );
    }
}

/// Deduced: the C# never creates other images than `ImageDisplayItem`; anything else in
/// the list is left out instead of being drawn.
#[test]
fn an_image_that_could_not_be_read_is_left_out() {
    let item = GaugeItem {
        binding: binding("hwinfo"),
        ..GaugeItem::default()
    };
    let mut state = GaugeState::default();
    let snapshot = publish("hwinfo", "", None);
    assert!(gauge_frame(&item, &snapshot, Duration::ZERO, &mut state).is_none());
}

/// Deduced from `CurrentImage`: the index rounded to even, which is the image the C#
/// takes the size of the element from.
#[test]
fn the_current_image_is_the_nearest_to_the_needle_rounded_to_even_deduced() {
    let image = || GaugeImage::Image(ImageItem::default());
    let item = GaugeItem {
        binding: binding("hwinfo"),
        animation_speed: 1.0,
        images: (0..4).map(|_| image()).collect(),
        ..GaugeItem::default()
    };
    let snapshot = publish("hwinfo", "", Some(measure(0.0, 0.0, None, 100.0)));
    let mut state = GaugeState::default();
    assert_eq!(state.current(), 0);
    // One image per second: 1/60 at the first frame, then where the time says.
    let mut now = Duration::from_secs(100);
    let mut at = |step: u64, state: &mut GaugeState| {
        now += Duration::from_millis(step);
        gauge_frame(&item, &snapshot, now, state).unwrap();
        state.current()
    };
    assert_eq!(at(0, &mut state), 0);
    assert_eq!(at(1000, &mut state), 1);
    assert_eq!(at(1000, &mut state), 2);
    assert_eq!(at(2000, &mut state), 3);
}
