//! Resizing a window from its border (`WindowChrome`, `DisplayWindow.xaml.cs:366-380`).

#![allow(clippy::unwrap_used)]

mod common;

use std::time::Duration;

use common::{Call, id, profile, rect, rig};
use ip_overlay::{OverlayEvent, Placed, Point, Zone};

fn moved_events(events: &[OverlayEvent]) -> Vec<&Placed> {
    let moved = events.iter().filter_map(|event| match event {
        OverlayEvent::Moved(placed) => Some(placed),
        _ => None,
    });
    moved.collect()
}

fn sizes(events: &[OverlayEvent]) -> Vec<(i32, i32)> {
    let sizes = events.iter().filter_map(|event| match event {
        OverlayEvent::Resized { width, height } => Some((*width, *height)),
        _ => None,
    });
    sizes.collect()
}

#[test]
fn a_drag_from_the_border_resizes_and_is_not_offered_to_the_program() {
    let mut rig = rig();
    rig.open_drawn(&profile());
    rig.press(2315, 345);
    rig.move_to(2365, 385, 10);
    rig.release(2365, 385, 20);
    let expected = [
        Call::Capture(id(1)),
        Call::Present(rect(2020, 200, 350, 190), 1),
        Call::Release,
    ];
    assert_eq!(rig.calls(), expected);
    let events = rig.heard.take();
    assert_eq!(
        events,
        [OverlayEvent::Resized {
            width: 350,
            height: 190
        }]
    );
}

#[test]
fn a_resize_from_the_left_saves_the_position_too() {
    let mut rig = rig();
    rig.open_drawn(&profile());
    rig.press(2021, 270);
    rig.move_to(1981, 270, 10);
    rig.release(1981, 270, 20);
    let events = rig.heard.take();
    assert_eq!(sizes(&events), [(340, 150)]);
    // The original saves no position here, and the window jumps back at the next
    // placement.
    assert_eq!(moved_events(&events).len(), 1);
    assert_eq!(moved_events(&events)[0].window_x, 60);
}

#[test]
fn a_size_held_for_300_ms_is_told_before_the_release() {
    let mut rig = rig();
    rig.open_drawn(&profile());
    rig.press(2315, 345);
    rig.move_to(2325, 345, 100);
    rig.engine.tick(Duration::from_millis(399));
    assert_eq!(sizes(&rig.heard.take()), []);
    rig.engine.tick(Duration::from_millis(400));
    rig.engine.tick(Duration::from_millis(900));
    assert_eq!(sizes(&rig.heard.take()), [(310, 150)]);
    rig.release(2325, 345, 1000);
    assert_eq!(sizes(&rig.heard.take()), []);
}

#[test]
fn the_profile_saved_during_a_resize_does_not_fight_the_pointer() {
    let mut rig = rig();
    rig.open_drawn(&profile());
    rig.press(2315, 345);
    rig.move_to(2365, 345, 100);
    rig.calls();
    // A stale profile arrives while the button is down: the window stays as dragged.
    rig.engine.update(profile());
    assert_eq!(rig.calls(), []);
    rig.release(2365, 345, 200);
    let mut saved = profile();
    saved.width = 350;
    rig.calls();
    rig.engine.update(saved);
    assert_eq!(rig.calls(), []);
}

#[test]
fn without_resize_the_border_is_part_of_the_window() {
    let mut rig = rig();
    let mut fixed = profile();
    fixed.resize = false;
    rig.open_drawn(&fixed);
    assert_eq!(
        rig.engine.zone(id(1), Point { x: 2315, y: 345 }),
        Zone::Inside
    );
    rig.press(2315, 345);
    rig.move_to(2325, 345, 10);
    rig.release(2325, 345, 20);
    assert!(
        rig.calls()
            .contains(&Call::Place(rect(2030, 200, 300, 150)))
    );
}

#[test]
fn the_border_grows_with_the_dpi_of_the_monitor() {
    let mut rig = rig();
    rig.open_drawn(&profile());
    let at = Point { x: 2308, y: 270 };
    assert_eq!(rig.engine.zone(id(1), at), Zone::Inside);
    rig.engine.desktop().dpi = 144;
    assert_eq!(rig.engine.zone(id(1), at), Zone::Right);
}
