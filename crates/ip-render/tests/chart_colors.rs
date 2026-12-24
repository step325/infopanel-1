//! The colors of the thresholds, and what fails or is left out.

#![allow(clippy::unwrap_used, clippy::panic)]

mod chart_common;
mod chart_scene;
mod common;

use chart_common::history;
use chart_scene::{RED, Scene, bar, donut, graph};
use ip_model::{DisplayItem, GraphType, TableSensorItem, TextItem};
use ip_render::RenderError;

#[test]
fn a_bar_takes_the_color_of_the_threshold_its_reading_reaches() {
    let mut item = bar("s");
    item.chart.threshold = Some(50.0);
    item.chart.threshold_color = "#FF00FF00".to_owned();
    item.chart.threshold2 = Some(80.0);
    item.chart.threshold2_color = "#FF0000FF".to_owned();
    let items = [DisplayItem::Bar(item)];
    let at = |value| Scene::new(history(&[]), &[("s", value)]).pixel(&items, 5, 5);
    assert_eq!(at(49.9), RED);
    assert_eq!(at(50.0), [0, 255, 0, 255]);
    assert_eq!(at(80.0), [255, 0, 0, 255]);
}

#[test]
fn a_histogram_keeps_its_fill_and_outlines_each_column_by_its_own_level() {
    let mut item = graph("s");
    item.graph_type = GraphType::Histogram;
    item.thickness = 10;
    item.step = 1;
    item.chart.frame = false;
    item.chart.background = false;
    item.fill_color = "#FFFFFFFF".to_owned();
    item.chart.color = "#FFFF0000".to_owned();
    item.chart.threshold = Some(80.0);
    item.chart.threshold_color = "#FF0000FF".to_owned();
    let mut scene = Scene::new(history(&[("s", &[100.0, 50.0])]), &[]);
    let items = [DisplayItem::Graph(item)];
    // The oldest sample, 100, is at the right: the columns start at 28 and 15.
    let right = scene.pixel(&items, 33, 19);
    assert!(right[0] > 100 && right[2] < 50, "{right:?}");
    let left = scene.pixel(&items, 20, 19);
    assert!(left[2] > 100 && left[0] < 50, "{left:?}");
    assert_eq!(scene.pixel(&items, 33, 15), [255, 255, 255, 255]);
}

#[test]
fn a_color_that_is_none_fails_a_graph_and_is_left_out_by_a_bar() {
    let mut broken = graph("s");
    broken.chart.background_color = "nothing".to_owned();
    broken.base.name = "broken".to_owned();
    let mut quiet = bar("s");
    quiet.chart.background_color = "nothing".to_owned();
    quiet.chart.frame_color = "nothing".to_owned();
    quiet.chart.frame = true;
    let mut scene = Scene::new(history(&[("s", &[50.0])]), &[("s", 50.0)]);
    let rendered = scene.draw(&[DisplayItem::Graph(broken), DisplayItem::Bar(quiet)]);
    let [failure] = rendered.failures.as_slice() else {
        panic!("{:?}", rendered.failures);
    };
    assert_eq!(failure.name, "broken");
    assert!(matches!(failure.error, RenderError::Color(_)));
    assert_eq!(&rendered.frame.data()[2 * 400 + 40..][..4], &RED);
}

#[test]
fn a_donut_too_narrow_for_a_ring_is_reported() {
    let mut item = donut("s");
    (item.chart.width, item.chart.height) = (1, 1);
    let mut scene = Scene::new(history(&[("s", &[50.0])]), &[]);
    let rendered = scene.draw(&[DisplayItem::Donut(item)]);
    let [failure] = rendered.failures.as_slice() else {
        panic!("{:?}", rendered.failures);
    };
    assert!(matches!(failure.error, RenderError::Donut(1)));
}

#[test]
fn a_table_item_without_a_table_writes_invalid_sensor_like_a_text() {
    let mut table = TableSensorItem::default();
    (table.base.x, table.base.y) = (0, 0);
    table.style.font = "Liberation Sans".to_owned();
    table.plugin_sensor_id = "s".to_owned();
    let mut text = TextItem {
        style: table.style.clone(),
        ..TextItem::default()
    };
    (text.base.x, text.base.y) = (0, 0);
    text.base.name = "Invalid sensor".to_owned();
    let mut scene = Scene::new(history(&[]), &[("s", 3.0)]);
    let written = scene.bytes(&[DisplayItem::Text(text)]);
    assert_eq!(scene.bytes(&[DisplayItem::TableSensor(table)]), written);
}
