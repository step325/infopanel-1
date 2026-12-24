//! What shapes keep from one frame to the next.

#![allow(clippy::unwrap_used)]

mod common;

use std::time::Duration;

use common::context;
use ip_eval::Locale;
use ip_model::{DisplayItem, GroupItem, Profile, ShapeItem};
use ip_render::Renderer;
use ip_sensors::Snapshot;

/// The C# starts the clock of a shape when the item is made, so shapes stay in phase
/// however late one is shown.
#[test]
fn a_gradient_turns_from_the_start_of_the_profile_not_from_its_first_drawing_deduced() {
    let shape = |x: i32| {
        let mut item = ShapeItem {
            width: 30,
            height: 30,
            show_frame: false,
            show_fill: true,
            fill_color: "#FFFF0000".to_owned(),
            show_gradient: true,
            gradient_color: "#FF00FF00".to_owned(),
            gradient_color2: "#FF0000FF".to_owned(),
            gradient_animation_speed: 90,
            ..ShapeItem::default()
        };
        (item.base.x, item.base.y) = (x, 0);
        item
    };
    let shown = DisplayItem::Shape(shape(0));
    let mut late = shape(40);
    late.base.hidden = true;
    let grouped = |late: &ShapeItem| {
        DisplayItem::Group(GroupItem {
            items: vec![DisplayItem::Shape(late.clone())],
            ..GroupItem::default()
        })
    };
    let profile = Profile {
        width: 80,
        height: 40,
        background_color: "#FF000000".to_owned(),
        ..Profile::default()
    };
    let (snapshot, locale) = (Snapshot::default(), Locale::INVARIANT);
    let mut frame_context = context(&snapshot, &locale);
    let mut renderer = Renderer::new();
    let mut at = |seconds: u64, late: &ShapeItem| {
        frame_context.charts.now = Duration::from_secs(seconds);
        let items = [shown.clone(), grouped(late)];
        renderer.render(&profile, &items, &frame_context).unwrap()
    };
    at(0, &late);
    late.base.hidden = false;
    at(1, &late);
    let drawn = at(3, &late).frame;
    let pixel = |x: usize, y: usize| &drawn.data()[(y * 80 + x) * 4..][..4];
    for y in [3, 15, 27] {
        assert_eq!(pixel(5, y), pixel(45, y), "row {y}");
    }
}
