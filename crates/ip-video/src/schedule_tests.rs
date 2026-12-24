use std::time::{Duration, Instant};

use super::{Clock, position, prestart_due, repetitions};
use crate::Rate;

const MS: Duration = Duration::from_millis(1);

fn ten_per_second() -> Rate {
    Rate::new(10, 1).unwrap_or(Rate::DEFAULT)
}

#[test]
fn frames_are_due_one_interval_apart() {
    let start = Instant::now();
    let mut clock = Clock::new(ten_per_second(), start);
    assert_eq!(clock.delay(start), Duration::ZERO);
    assert_eq!(clock.delay(start), 100 * MS);
    assert_eq!(clock.delay(start + 130 * MS), 70 * MS);
}

#[test]
fn a_late_clock_starts_again_instead_of_rushing() {
    let start = Instant::now();
    let mut clock = Clock::new(ten_per_second(), start);
    assert_eq!(clock.delay(start), Duration::ZERO);
    // A little late: the next frames stay on the original beat.
    assert_eq!(clock.delay(start + 150 * MS), Duration::ZERO);
    assert_eq!(clock.delay(start + 150 * MS), 50 * MS);
    // More than two frames late: the beat restarts from now.
    assert_eq!(clock.delay(start + 900 * MS), Duration::ZERO);
    assert_eq!(clock.delay(start + 900 * MS), 100 * MS);
}

#[test]
fn only_videos_shorter_than_two_seconds_are_repeated_in_one_process() {
    assert_eq!(repetitions(None), 1);
    assert_eq!(repetitions(Some(Duration::from_secs(60))), 1);
    assert_eq!(repetitions(Some(Duration::from_secs(2))), 1);
    assert_eq!(repetitions(Some(Duration::from_secs(1))), 2);
    assert_eq!(repetitions(Some(300 * MS)), 7);
    assert_eq!(repetitions(Some(Duration::from_nanos(1))), 1000);
}

#[test]
fn the_position_is_inside_the_video() {
    let second = Some(Duration::from_secs(1));
    let rate = ten_per_second();
    assert_eq!(position(rate, 0, second, 1), Duration::ZERO);
    assert_eq!(position(rate, 25, second, 1), 2500 * MS);
    assert_eq!(position(rate, 25, second, 2), 500 * MS);
    assert_eq!(position(rate, 25, None, 1), 2500 * MS);
}

#[test]
fn the_next_process_starts_one_second_before_the_end() {
    let rate = ten_per_second();
    assert!(!prestart_due(1, Some(100), rate));
    assert!(!prestart_due(89, Some(100), rate));
    assert!(prestart_due(90, Some(100), rate));
    assert!(prestart_due(120, Some(100), rate));
    // Nothing says how long the pass is: at once.
    assert!(prestart_due(1, None, rate));
}
