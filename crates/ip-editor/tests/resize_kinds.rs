//! What each kind of item stores when a handle changes its size.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::sizes::{alone, frame, measure, pull};
use ip_editor::Handle;
use ip_model::{DisplayItem, DonutItem, GaugeItem, GraphItem, GuideItem, ImageItem, TextItem};

#[test]
fn a_press_and_release_on_a_handle_changes_nothing() {
    let mut session = alone(DisplayItem::Text(TextItem::default()), 10, 10);
    let item = pull(&mut session, Handle::East, 0.2, 0.0);
    let DisplayItem::Text(text) = item else {
        panic!("a text");
    };
    assert_eq!(text.style.width, 0, "the width stays free");
    assert!(!session.can_undo());
}

#[test]
fn a_text_takes_a_fixed_width_without_its_glow_and_its_right_alignment() {
    let mut text = TextItem::default();
    (
        text.style.right_align,
        text.style.glow_enabled,
        text.style.glow_radius,
    ) = (true, true, 4);
    let mut session = alone(DisplayItem::Text(text), 100, 10);
    let handles: Vec<Handle> = session.handles(&measure).iter().map(|one| one.0).collect();
    assert_eq!(handles, [Handle::East, Handle::West]);
    let item = pull(&mut session, Handle::West, -10.0, 0.0);
    let DisplayItem::Text(text) = &item else {
        panic!("a text");
    };
    // The text covered 40..100: fixed at 70 wide it starts at 30.
    assert_eq!((text.style.width, text.base.x, text.base.y), (70, 30, 10));
}

#[test]
fn an_image_stores_its_size_before_the_scale() {
    let mut image = ImageItem::default();
    image.image.scale = 50;
    let mut session = alone(DisplayItem::Image(image), 0, 0);
    let DisplayItem::Image(image) = pull(&mut session, Handle::East, 10.0, 0.0) else {
        panic!("an image");
    };
    // 20 pixels shown of its own 40; 30 shown are 60 stored; the height stays its own.
    assert_eq!((image.image.width, image.image.height), (60, 0));
}

#[test]
fn a_gauge_gets_both_sides() {
    let mut session = alone(DisplayItem::Gauge(GaugeItem::default()), 0, 0);
    let DisplayItem::Gauge(gauge) = pull(&mut session, Handle::East, 10.0, 0.0) else {
        panic!("a gauge");
    };
    assert_eq!((gauge.width, gauge.height), (40, 30));
}

fn donut(width: i32, height: i32) -> DisplayItem {
    let mut donut = DonutItem::default();
    (donut.chart.width, donut.chart.height) = (width, height);
    // A new one is rotated, which would turn the handles with it.
    donut.base.rotation = 0;
    DisplayItem::Donut(donut)
}

#[test]
fn a_donut_stays_round() {
    let mut session = alone(donut(100, 100), 0, 0);
    let item = pull(&mut session, Handle::SouthEast, 11.0, 3.0);
    assert_eq!(frame(&item), (0, 0, 112, 112));
    let DisplayItem::Donut(donut_item) = item else {
        panic!("a donut");
    };
    assert_eq!(donut_item.radius(), 56);

    // One that is not round yet takes the side that changed most, from its width.
    let mut session = alone(donut(400, 50), 0, 0);
    let item = pull(&mut session, Handle::SouthEast, 2.0, 30.0);
    assert_eq!(frame(&item), (0, 0, 430, 430));
}

#[test]
fn a_chart_takes_both_sides_and_a_guide_only_its_length() {
    let mut session = alone(DisplayItem::Graph(GraphItem::default()), 0, 0);
    let (_, _, width, height) = frame(&session.items()[0]);
    let item = pull(&mut session, Handle::SouthEast, 4.0, 6.0);
    assert_eq!(frame(&item), (0, 0, width + 4, height + 6));

    let guide = GuideItem {
        length: 100,
        ..GuideItem::default()
    };
    let mut session = alone(DisplayItem::Guide(guide), 50, 50);
    let DisplayItem::Guide(guide) = pull(&mut session, Handle::East, 20.0, 9.0) else {
        panic!("a guide");
    };
    // The position of a guide is its center, which follows the pulled end by half.
    assert_eq!((guide.length, guide.base.x, guide.base.y), (120, 60, 50));
}
