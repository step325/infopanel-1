//! The behaviour of charts that a still picture does not show: what is drawn without
//! data, when the history is sampled and what is remembered between frames.

#![allow(clippy::unwrap_used, clippy::panic)]

mod chart_common;
mod chart_scene;
mod common;

use std::time::Duration;

use chart_common::{INTERVAL, history, id};
use chart_scene::{Scene, bar, donut, graph};
use ip_model::{DisplayItem, TextItem};
use ip_sensors::History;

#[test]
fn without_samples_a_graph_and_a_donut_draw_nothing_but_a_bar_draws() {
    let mut scene = Scene::new(history(&[]), &[("s", 50.0)]);
    let empty = scene.bytes(&[]);
    assert_eq!(scene.bytes(&[DisplayItem::Graph(graph("s"))]), empty);
    assert_eq!(scene.bytes(&[DisplayItem::Donut(donut("s"))]), empty);
    assert_eq!(scene.filled(&[DisplayItem::Bar(bar("s"))]), 50);
}

#[test]
fn a_bar_without_a_reading_shows_its_background_only() {
    let mut scene = Scene::new(history(&[]), &[]);
    let mut item = bar("s");
    item.chart.background_color = "#FF00FF00".to_owned();
    let items = [DisplayItem::Bar(item)];
    assert_eq!(scene.pixel(&items, 0, 5), [0, 255, 0, 255]);
}

#[test]
fn the_history_is_sampled_by_the_frames_that_draw_a_chart() {
    let shared = History::new(INTERVAL);
    shared.series(&id("s"));
    let mut scene = Scene::new(shared, &[("s", 7.0)]);
    scene.now = INTERVAL * 2;
    scene.draw(&[DisplayItem::Text(TextItem::default())]);
    assert!(scene.history.series(&id("s")).is_empty());
    scene.draw(&[DisplayItem::Graph(graph("s")), DisplayItem::Bar(bar("s"))]);
    assert_eq!(scene.history.series(&id("s")), [7.0]);
}

#[test]
fn a_bar_grows_from_zero_and_each_item_remembers_its_own_value() {
    let mut scene = Scene::new(history(&[]), &[("s", 100.0)]);
    scene.preview = false;
    let one = [DisplayItem::Bar(bar("s"))];
    let first = scene.filled(&one);
    assert!((1..100).contains(&first), "{first}");
    scene.now += Duration::from_millis(33);
    let second = scene.filled(&one);
    assert!(second > first, "{second} after {first}");
    let mut lower = bar("s");
    lower.base.y = 20;
    scene.now += Duration::from_millis(33);
    let data = scene.bytes(&[one[0].clone(), DisplayItem::Bar(lower)]);
    let fresh = &data[20 * 400..21 * 400];
    let fresh = fresh.as_chunks::<4>().0.iter().filter(|p| p[2] > 127);
    assert_eq!(fresh.count(), first);
}

/// Filled pixels of the row `y` of a frame.
fn filled_row(data: &[u8], y: usize) -> usize {
    let row = data[y * 400..(y + 1) * 400].as_chunks::<4>().0;
    row.iter().filter(|pixel| pixel[2] > 127).count()
}

/// `GraphDraw.cs` files the memory under the identifier of the item, not its place.
#[test]
fn a_chart_keeps_its_memory_when_the_list_changes_deduced() {
    let mut scene = Scene::new(history(&[]), &[("full", 100.0), ("empty", 0.0)]);
    let full = DisplayItem::Bar(bar("full"));
    let mut lower = bar("empty");
    lower.base.y = 20;
    let empty = DisplayItem::Bar(lower);
    scene.bytes(&[full.clone(), empty.clone()]);
    scene.preview = false;
    scene.now += Duration::from_millis(66);
    let alone = scene.bytes(std::slice::from_ref(&empty));
    assert_eq!(filled_row(&alone, 20), 0, "takes over its neighbour");
    scene.now += Duration::from_millis(66);
    scene.bytes(&[full.clone(), empty.clone()]);
    scene.now += Duration::from_millis(66);
    let pushed_down = [DisplayItem::Text(TextItem::default()), full];
    assert_eq!(scene.filled(&pushed_down), 100, "starts again from zero");
}
