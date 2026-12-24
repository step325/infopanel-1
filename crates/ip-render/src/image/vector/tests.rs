use std::sync::Arc;
use std::time::Duration;

use ip_svg::Picture;

use super::{KEPT, Vector};

fn picture(size: (u32, u32)) -> Picture {
    Picture {
        natural: (2, 2),
        size,
        margins: [0; 4],
        pixels: vec![255; (size.0 * size.1 * 4) as usize],
    }
}

fn vector() -> Vector {
    Vector::new(Arc::from(*b"<svg/>"), &picture((2, 2))).unwrap()
}

/// Asks for `size` as the store does, and answers when `answer` says so.
fn asks(vector: &mut Vector, side: u32, millis: u64, answer: bool) -> bool {
    let size = (side, side);
    let now = Duration::from_millis(millis);
    let asked = vector.want(size, now).is_some();
    if asked {
        vector.asked(size, u64::from(side));
        if answer {
            vector.accept(size, &picture(size)).unwrap();
        }
    }
    asked
}

#[test]
fn each_size_is_asked_for_once_and_the_natural_one_never() {
    let mut vector = vector();
    assert!(!asks(&mut vector, 2, 0, true));
    assert!(asks(&mut vector, 8, 0, false));
    assert!(!asks(&mut vector, 8, 10, false));
    assert_eq!(vector.shown((8, 8)).size, (2, 2));
    assert!(vector.expects((8, 8), 8));
    vector.accept((8, 8), &picture((8, 8))).unwrap();
    assert!(!asks(&mut vector, 8, 20, false));
    assert_eq!(vector.shown((8, 8)).size, (8, 8));
}

#[test]
fn no_more_than_a_few_sizes_are_held() {
    let mut vector = vector();
    for i in 0..KEPT as u32 {
        assert!(asks(&mut vector, 10 + i, 100 * u64::from(i), true));
    }
    // All drawn a moment ago: one more is stretched from the closest one.
    assert!(!asks(&mut vector, 30, 500, true));
    assert_eq!(vector.shown((9, 9)).size, (10, 10));
    assert_eq!(vector.shown((30, 30)).size, (13, 13));
    // A second later the longest unused makes room.
    for i in 1..KEPT as u32 {
        assert!(!asks(&mut vector, 10 + i, 1500, true));
    }
    assert!(asks(&mut vector, 30, 1600, true));
    assert_eq!(vector.sizes.len(), KEPT);
    assert!(!vector.sizes.contains_key(&(10, 10)));
}

#[test]
fn a_size_nobody_draws_expires() {
    let mut vector = vector();
    asks(&mut vector, 8, 0, true);
    vector.sweep(Duration::from_millis(4999));
    assert_eq!(vector.sizes.len(), 1);
    vector.sweep(Duration::from_secs(5));
    assert!(vector.sizes.is_empty());
}

#[test]
fn a_new_file_keeps_the_sizes_on_screen_until_they_are_drawn_again() {
    let mut old = vector();
    asks(&mut old, 8, 0, true);
    let mut new = vector();
    new.adopt(&mut old);
    assert_eq!(new.shown((8, 8)).size, (8, 8));
    assert!(asks(&mut new, 8, 10, false));
}
