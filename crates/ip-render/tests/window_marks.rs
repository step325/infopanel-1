//! The marks of the editor on the frame of a window and on nobody else's: the previews,
//! the canvas, the panels and the web page get the profile as it looks. The nearest test
//! is `one_drawing_gives_the_clean_frame_and_the_frame_of_a_window` of `fps_band.rs`,
//! which draws no item and has no time to choose.

#![allow(clippy::unwrap_used)]

mod common;

use std::time::Duration;

use common::context;
use ip_eval::Locale;
use ip_model::{DisplayItem, GroupItem, ItemId, Profile, ShapeItem};
use ip_render::{Decorations, Grid, Renderer, Selection};
use ip_sensors::Snapshot;

fn profile() -> Profile {
    Profile {
        width: 100,
        height: 60,
        background_color: "#FF000000".to_owned(),
        ..Profile::default()
    }
}

fn shape(x: i32) -> ShapeItem {
    let mut shape = ShapeItem {
        width: 20,
        height: 20,
        show_frame: false,
        show_gradient: false,
        gradient_animation_speed: 0,
        ..ShapeItem::default()
    };
    (shape.base.x, shape.base.y) = (x, 20);
    shape
}

/// One shape of its own and one inside a group.
fn items() -> (Vec<DisplayItem>, ItemId, ItemId) {
    let alone = shape(10);
    let chosen = alone.base.id;
    let mut group = GroupItem::default();
    group.items.push(DisplayItem::Shape(shape(60)));
    let hovered = group.base.id;
    let items = vec![DisplayItem::Shape(alone), DisplayItem::Group(group)];
    (items, chosen, hovered)
}

/// The frame of everybody, that of a window and that of one drawing with everything, at
/// `millis` of the drawing thread.
fn frames(decorations: &Decorations<'_>, millis: u64) -> (Vec<u8>, Option<Vec<u8>>, Vec<u8>) {
    let (items, ..) = items();
    draw(&items, decorations, millis)
}

fn draw(
    items: &[DisplayItem],
    decorations: &Decorations<'_>,
    millis: u64,
) -> (Vec<u8>, Option<Vec<u8>>, Vec<u8>) {
    let (snapshot, locale) = (Snapshot::default(), Locale::INVARIANT);
    let mut at = context(&snapshot, &locale);
    at.charts.now = Duration::from_millis(millis);
    let (clean, window) = Renderer::new()
        .render_for_windows(&profile(), items, &at, decorations)
        .unwrap();
    assert!(clean.failures.is_empty(), "{:?}", clean.failures);
    let whole = Renderer::new()
        .render_decorated(&profile(), items, &at, decorations)
        .unwrap();
    let window = window.map(|frame| frame.data().to_vec());
    (
        clean.frame.data().to_vec(),
        window,
        whole.frame.data().to_vec(),
    )
}

fn marks<'a>(selected: &'a [ItemId], hover_group: Option<ItemId>) -> Decorations<'a> {
    Decorations {
        selection: Some(Selection {
            items: selected,
            color: "#FF00FF00",
            grid: Some(Grid {
                spacing: 25.0,
                color: "#FF808080",
            }),
        }),
        hover_group,
        ..Decorations::default()
    }
}

#[test]
fn the_boxes_the_grid_and_the_hovered_group_are_of_the_window_alone() {
    let (items, chosen, hovered) = items();
    let plain = draw(&items, &Decorations::default(), 0).0;
    let selected = [chosen];
    for (decorations, millis) in [
        (marks(&selected, None), 0),
        // The boxes are off, the grid stays.
        (marks(&selected, None), 700),
        (marks(&[], Some(hovered)), 0),
        (marks(&selected, Some(hovered)), 0),
    ] {
        let (clean, window, whole) = draw(&items, &decorations, millis);
        assert_eq!(clean, plain, "{millis}");
        assert_ne!(whole, plain, "{millis}");
        assert_eq!(window, Some(whole), "{millis}");
    }
}

#[test]
fn with_nothing_to_mark_there_is_no_frame_of_the_window() {
    let gone = [ShapeItem::default().base.id];
    for decorations in [Decorations::default(), marks(&gone, None)] {
        let (clean, window, whole) = frames(&decorations, 0);
        assert_eq!(window, None);
        assert_eq!(clean, whole);
    }
}
