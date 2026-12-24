//! Resizing with the handles of the internal canvas. The Windows program has no such
//! handles: the minimum of one pixel is the limit of its property panels, the rest is
//! the geometry of a rectangle turned around its center.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::select;
use common::sizes::{alone, frame, measure, pull, shape};
use ip_editor::{Handle, Point, base_mut};
use ip_model::{DisplayItem, TableSensorItem};

#[test]
fn each_handle_moves_its_sides_and_leaves_the_opposite_ones() {
    let cases = [
        (Handle::NorthWest, (15, 27, 95, 53)),
        (Handle::North, (10, 27, 100, 53)),
        (Handle::NorthEast, (10, 27, 105, 53)),
        (Handle::East, (10, 20, 105, 60)),
        (Handle::SouthEast, (10, 20, 105, 67)),
        (Handle::South, (10, 20, 100, 67)),
        (Handle::SouthWest, (15, 20, 95, 67)),
        (Handle::West, (15, 20, 95, 60)),
    ];
    for (handle, expected) in cases {
        let mut session = alone(shape(100, 60), 10, 20);
        let item = pull(&mut session, handle, 5.0, 7.0);
        assert_eq!(frame(&item), expected, "{handle:?}");
        assert!(session.undo(), "a resize is one step");
        assert_eq!(frame(&session.items()[0]), (10, 20, 100, 60));
        assert!(!session.can_undo());
    }
}

#[test]
fn no_side_gets_shorter_than_a_pixel() {
    let mut session = alone(shape(100, 60), 10, 20);
    let item = pull(&mut session, Handle::NorthWest, 500.0, 500.0);
    assert_eq!(frame(&item), (109, 79, 1, 1));
}

#[test]
fn a_rotated_item_keeps_its_opposite_corner_in_place() {
    let mut item = shape(100, 60);
    base_mut(&mut item).unwrap().rotation = 90;
    let mut session = alone(item, 0, 0);
    let handles = session.handles(&measure);
    let east = handles
        .iter()
        .find(|(one, _)| *one == Handle::East)
        .unwrap()
        .1;
    // Turned by 90 degrees about (50, 30), the right side points down.
    assert!((east.x - 50.0).abs() < 1e-9 && (east.y - 80.0).abs() < 1e-9);
    let item = pull(&mut session, Handle::East, 0.0, 20.0);
    // The new center is (50, 40): the left side, now on top, stays at y = -20.
    assert_eq!(frame(&item), (-10, 10, 120, 60));
}

#[test]
fn there_are_handles_on_one_free_visible_resizable_item_only() {
    let table = alone(DisplayItem::TableSensor(TableSensorItem::default()), 0, 0);
    assert!(table.handles(&measure).is_empty());
    for (hidden, locked) in [(true, false), (false, true)] {
        let mut item = shape(10, 10);
        let base = base_mut(&mut item).unwrap();
        (base.hidden, base.is_locked) = (hidden, locked);
        assert!(alone(item, 0, 0).handles(&measure).is_empty());
    }
    let mut two = common::session("a@0,0 b@20,0");
    select(&mut two, "a,b");
    assert!(two.handles(&common::measure).is_empty());
    let free = alone(shape(10, 10), 0, 0);
    assert_eq!(free.handles(&measure).len(), 8);
    assert_eq!(
        free.handle_at(Point::new(11.0, 11.0), 3.0, &measure),
        Some(Handle::SouthEast)
    );
    assert_eq!(free.handle_at(Point::new(30.0, 30.0), 3.0, &measure), None);
}
