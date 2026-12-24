use std::sync::Arc;
use std::time::Duration;

use ip_svg::Picture;

use super::{ON_THE_WAY, Vector};

fn picture(size: (u32, u32)) -> Picture {
    Picture {
        natural: (2, 2),
        size,
        margins: [0; 4],
        pixels: vec![255; (size.0 * size.1 * 4) as usize],
    }
}

fn vector() -> Vector {
    Vector::new(Arc::from(*b"<svg/>"), (2, 2))
}

fn at(millis: u64) -> Duration {
    Duration::from_millis(millis)
}

/// Asks for `side` as the store does, and answers when `answer` says so.
fn asks(vector: &mut Vector, side: u32, millis: u64, answer: bool) -> bool {
    let size = (side, side);
    let asked = vector.want(size, at(millis));
    if asked {
        vector.asked(size, u64::from(side), 0, at(millis));
        if answer {
            let drawn = vector.accept(u64::from(side), &picture(size), usize::MAX);
            drawn.unwrap();
        }
    }
    asked
}

fn shown(vector: &mut Vector, side: u32, millis: u64) -> Option<u32> {
    let drawn = vector.shown((side, side), at(millis));
    drawn.map(|drawn| drawn.size.0)
}

#[test]
fn each_size_is_asked_for_once() {
    let mut vector = vector();
    assert!(asks(&mut vector, 8, 0, false));
    assert!(!asks(&mut vector, 8, 10, false));
    assert_eq!(shown(&mut vector, 8, 10), None);
    vector.accept(8, &picture((8, 8)), usize::MAX).unwrap();
    assert!(!asks(&mut vector, 8, 20, false));
    assert_eq!(shown(&mut vector, 8, 20), Some(8));
}

/// The smallest drawing that covers the box, or else the largest.
#[test]
fn a_size_without_a_drawing_borrows_the_closest_one() {
    let mut vector = vector();
    for side in [10, 20, 30] {
        asks(&mut vector, side, 0, true);
    }
    assert_eq!(shown(&mut vector, 12, 0), Some(20));
    assert_eq!(shown(&mut vector, 40, 0), Some(30));
}

#[test]
fn only_a_few_drawings_are_on_their_way_at_once_and_any_number_is_held() {
    let mut vector = vector();
    for i in 0..ON_THE_WAY as u32 {
        assert!(asks(&mut vector, 10 + i, 0, false));
    }
    assert!(!asks(&mut vector, 30, 0, false));
    for i in 0..ON_THE_WAY as u32 {
        vector
            .accept(u64::from(10 + i), &picture((10 + i, 10 + i)), usize::MAX)
            .unwrap();
    }
    for side in 30..50 {
        assert!(asks(&mut vector, side, 0, true));
    }
    assert_eq!(shown(&mut vector, 10, 0), Some(10));
}

#[test]
fn a_size_nobody_draws_expires_unless_it_was_the_last_shown() {
    let mut vector = vector();
    asks(&mut vector, 8, 0, true);
    asks(&mut vector, 9, 100, true);
    let held = |vector: &Vector| vector.sizes.len();
    vector.sweep(at(4999), false);
    assert_eq!(held(&vector), 2);
    vector.sweep(at(5000), true);
    assert_eq!(held(&vector), 2);
    vector.sweep(at(60_000), false);
    assert_eq!((held(&vector), shown(&mut vector, 9, 0)), (1, Some(9)));
}

#[test]
fn a_drawing_is_cut_to_its_box_when_there_is_room_for_no_more() {
    let mut vector = vector();
    assert!(vector.want((2, 2), at(0)));
    vector.asked((2, 2), 1, 16, at(0));
    let mut wide = picture((2, 2));
    wide.margins = [1, 0, 1, 0];
    wide.pixels = (0..32).collect();
    vector.accept(1, &wide, 16).unwrap();
    assert_eq!(vector.held(), 16);
}

#[test]
fn a_new_file_keeps_the_sizes_on_screen_until_they_are_drawn_again() {
    let mut old = vector();
    asks(&mut old, 8, 0, true);
    let mut new = vector();
    new.adopt(&mut old);
    assert_eq!(shown(&mut new, 8, 0), Some(8));
    assert!(asks(&mut new, 8, 10, false));
}

/// However long it takes, or a file replaced often would never be shown.
#[test]
fn a_drawing_on_its_way_when_the_file_changes_is_still_taken() {
    let mut old = vector();
    assert!(old.want((8, 8), at(0)));
    old.asked((8, 8), 8, 256, at(0));
    let mut new = vector();
    new.adopt(&mut old);
    assert_eq!(new.held(), 256);
    assert!(!asks(&mut new, 8, 10, false));
    new.accept(8, &picture((8, 8)), usize::MAX).unwrap();
    assert_eq!(shown(&mut new, 8, 10), Some(8));
    assert!(asks(&mut new, 8, 20, false));
}

/// What the helper would not draw of the older file says nothing of the new one.
#[test]
fn a_refusal_of_the_older_file_is_not_held_against_the_new_one() {
    let mut old = vector();
    for side in [9, 10, 11] {
        assert!(asks(&mut old, side, 0, false), "{side}");
    }
    let mut new = vector();
    new.adopt(&mut old);
    for side in [9, 10, 11] {
        new.fail(u64::from(side), false, at(0));
        assert!(asks(&mut new, side, 10, false), "{side}");
    }
}

/// Nor what only may pass: the new file has not been tried.
#[test]
fn a_timeout_of_the_older_file_does_not_delay_the_new_one() {
    let mut old = vector();
    assert!(asks(&mut old, 8, 0, false));
    let mut new = vector();
    new.adopt(&mut old);
    new.fail(8, true, at(0));
    assert!(asks(&mut new, 8, 10, false));
}

/// Each pause is twice the one before.
#[test]
fn what_may_pass_is_asked_again_after_pauses_that_double() {
    let mut vector = vector();
    assert!(asks(&mut vector, 8, 0, false));
    let mut now = 0;
    for pause in [10_000, 20_000, 40_000] {
        vector.fail(8, true, at(now));
        assert!(!asks(&mut vector, 8, now + pause - 1, false), "{pause}");
        now += pause;
        assert!(asks(&mut vector, 8, now, false), "{pause}");
    }
}

/// A refusal is for that size only, and three of them end the asking.
#[test]
fn three_refused_sizes_end_the_asking() {
    let mut vector = vector();
    for side in [9, 10, 11] {
        assert!(asks(&mut vector, side, 0, false), "{side}");
        vector.fail(u64::from(side), false, at(0));
        assert!(!asks(&mut vector, side, 100_000, false));
    }
    assert!(!asks(&mut vector, 12, 100_000, false));
}
