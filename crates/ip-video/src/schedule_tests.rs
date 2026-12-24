use std::time::{Duration, Instant};

use super::{
    Clock, backoff, expected_frames, frames_of_a_play, position, prestart_due, repetitions,
    repetitions_of,
};
use crate::info::Header;
use crate::{Rate, Size, VideoInfo};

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
    let rate = ten_per_second();
    assert_eq!(position(rate, 0, Some(10), 1), Duration::ZERO);
    assert_eq!(position(rate, 25, Some(10), 1), 2500 * MS);
    assert_eq!(position(rate, 25, Some(10), 2), 500 * MS);
    assert_eq!(position(rate, 25, None, 1), 2500 * MS);
}

/// A video of 64 by 48 at ten frames a second.
fn video(video_seconds: Option<f64>, file_seconds: f64) -> VideoInfo {
    VideoInfo::new(Header {
        size: Size::new(64, 48),
        degrees: None,
        frame_rate: Some(ten_per_second()),
        video_seconds,
        file_seconds: Some(file_seconds),
        declares_matrix: true,
    })
}

#[test]
fn a_length_of_the_file_alone_is_never_taken_as_the_period() {
    let mp4 = video(Some(1.0), 1.6);
    assert_eq!(frames_of_a_play(&mp4, None), Some(10));
    assert_eq!(frames_of_a_play(&mp4, Some(9)), Some(10));
    // As in MKV: until a whole pass has been counted, one play for each process.
    let mkv = video(None, 1.6);
    assert_eq!(frames_of_a_play(&mkv, None), None);
    assert_eq!(repetitions_of(ten_per_second(), None), 1);
    assert_eq!(expected_frames(&mkv, None, 1), Some(16));
    assert_eq!(frames_of_a_play(&mkv, Some(10)), Some(10));
    assert_eq!(repetitions_of(ten_per_second(), Some(10)), 2);
    assert_eq!(expected_frames(&mkv, Some(10), 2), Some(20));
    assert_eq!(expected_frames(&mp4, None, 2), Some(20));
}

#[test]
fn the_wait_between_attempts_doubles_up_to_thirty_seconds() {
    let second = Duration::from_secs(1);
    let waits = [1, 3, 4, 7, 8, 1000].map(|failures| backoff(2 * second, failures, 3));
    assert_eq!(waits, [2, 2, 4, 30, 30, 30].map(|s| second * s));
    // A longer delay asked by whoever opens the player is kept.
    assert_eq!(backoff(60 * second, 9, 3), 60 * second);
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
