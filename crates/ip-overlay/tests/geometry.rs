//! The border that resizes and the rectangle a drag leads to. The 10 units of the border
//! are read from `DisplayWindow.xaml:31`; that WPF scales them with the DPI is deduced.

#![allow(clippy::unwrap_used)]

use ip_overlay::{Gesture, MAX_SIDE, Point, Zone, border_width, zone_at};
use ip_platform::Rect;

const WINDOW: Rect = Rect {
    x: 100,
    y: 200,
    width: 300,
    height: 150,
};

fn at(x: i32, y: i32) -> Point {
    Point { x, y }
}

#[test]
fn the_border_is_ten_units_of_the_dpi_of_the_monitor() {
    assert_eq!(border_width(96), 10);
    assert_eq!(border_width(120), 13);
    assert_eq!(border_width(144), 15);
    assert_eq!(border_width(192), 20);
    // A DPI the system could not tell.
    assert_eq!(border_width(0), 10);
}

#[test]
fn each_side_and_corner_is_told_from_the_inside() {
    let cases = [
        (100, 275, Zone::Left),
        (109, 275, Zone::Left),
        (110, 275, Zone::Inside),
        (389, 275, Zone::Inside),
        (390, 275, Zone::Right),
        (399, 275, Zone::Right),
        (250, 200, Zone::Top),
        (250, 209, Zone::Top),
        (250, 210, Zone::Inside),
        (250, 340, Zone::Bottom),
        (105, 205, Zone::TopLeft),
        (395, 205, Zone::TopRight),
        (105, 345, Zone::BottomLeft),
        (395, 345, Zone::BottomRight),
        // Outside: the pointer of a captured drag.
        (99, 275, Zone::Inside),
        (400, 275, Zone::Inside),
    ];
    for (x, y, zone) in cases {
        assert_eq!(zone_at(WINDOW, at(x, y), 10), zone, "at {x},{y}");
    }
}

#[test]
fn a_move_keeps_the_point_that_was_grabbed_under_the_pointer() {
    let gesture = Gesture::moving(WINDOW, at(130, 240));
    let moved = gesture.follow(at(-20, 1000));
    let expected = Rect {
        x: -50,
        y: 960,
        ..WINDOW
    };
    assert_eq!(moved, expected);
    assert_eq!(gesture.follow(at(130, 240)), WINDOW);
    assert!(!gesture.resizes());
}

#[test]
fn the_right_and_bottom_sides_grow_without_moving_the_corner() {
    let gesture = Gesture::resizing(Zone::BottomRight, WINDOW, at(395, 345), (1, 1));
    let grown = gesture.follow(at(445, 325));
    let expected = Rect {
        width: 350,
        height: 130,
        ..WINDOW
    };
    assert_eq!(grown, expected);
    assert!(gesture.resizes());
}

#[test]
fn the_left_and_top_sides_move_the_corner_and_keep_the_far_one() {
    let gesture = Gesture::resizing(Zone::TopLeft, WINDOW, at(105, 205), (1, 1));
    let grown = gesture.follow(at(55, 225));
    let expected = Rect {
        x: 50,
        y: 220,
        width: 350,
        height: 130,
    };
    assert_eq!(grown, expected);
}

#[test]
fn one_side_leaves_the_other_measure_alone() {
    let left = Gesture::resizing(Zone::Left, WINDOW, at(100, 275), (1, 1));
    let wider = left.follow(at(90, 900));
    let expected = Rect {
        x: 90,
        width: 310,
        ..WINDOW
    };
    assert_eq!(wider, expected);
    let top = Gesture::resizing(Zone::Top, WINDOW, at(250, 200), (1, 1));
    let taller = top.follow(at(900, 180));
    let expected = Rect {
        y: 180,
        height: 170,
        ..WINDOW
    };
    assert_eq!(taller, expected);
}

#[test]
fn a_size_stops_at_the_smallest_and_at_the_largest() {
    let gesture = Gesture::resizing(Zone::TopLeft, WINDOW, at(105, 205), (136, 39));
    let smallest = gesture.follow(at(5_000, 5_000));
    let expected = Rect {
        x: 400 - 136,
        y: 350 - 39,
        width: 136,
        height: 39,
    };
    assert_eq!(smallest, expected);
    let largest = Gesture::resizing(Zone::BottomRight, WINDOW, at(395, 345), (1, 1));
    let grown = largest.follow(at(i32::MAX, i32::MAX));
    assert_eq!((grown.width, grown.height), (MAX_SIDE, MAX_SIDE));
    assert_eq!(MAX_SIDE, 10_000);
}

#[test]
fn a_window_already_below_the_smallest_does_not_jump_when_grabbed() {
    let small = Rect {
        width: 50,
        height: 20,
        ..WINDOW
    };
    let gesture = Gesture::resizing(Zone::BottomRight, small, at(149, 219), (136, 39));
    assert_eq!(gesture.follow(at(149, 219)), small);
    let narrower = gesture.follow(at(100, 100));
    assert_eq!((narrower.width, narrower.height), (50, 20));
}
