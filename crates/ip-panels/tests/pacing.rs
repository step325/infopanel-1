//! The pace of the frames, observed by `tools/oracle/beada` on the formula of
//! `BeadaPanelDeviceTask.cs:217` and on `FpsCounter`.

mod common;

use std::time::Duration;

use common::vectors;
use ip_panels::{Cadence, FpsCounter};

const MS: fn(u64) -> Duration = Duration::from_millis;

#[test]
fn the_period_is_that_of_the_csharp() {
    let cadence = Cadence {
        send_time_percent: 90,
    };
    let cases = vectors(include_str!("data/pacing.txt"));
    assert_eq!(cases.len(), 45);
    for case in cases {
        let number = |at: usize| case[at].parse::<u64>().unwrap();
        let rate = u32::try_from(number(0)).unwrap();
        let period = cadence.period(rate, MS(number(1)));
        assert_eq!(period, MS(number(2)), "{case:?}");
    }
}

// The C# divides by zero (`BeadaPanelDeviceTask.cs:217`).
#[test]
fn a_target_of_zero_frames_counts_as_one() {
    let cadence = Cadence {
        send_time_percent: 90,
    };
    assert_eq!(cadence.period(0, Duration::ZERO), MS(1000));
}

#[test]
fn the_frame_time_is_the_truncated_mean_of_the_last_60_sends() {
    let mut counter = FpsCounter::new(60, Duration::ZERO);
    for case in vectors(include_str!("data/frame_times.txt")) {
        counter.record(Duration::ZERO, MS(case[0].parse().unwrap()));
        assert_eq!(counter.frame_time(), MS(case[1].parse().unwrap()));
    }
}

// Deduced from `FpsCounter.cs:39-46`: the C# uses its own stopwatch.
#[test]
fn the_rate_is_counted_over_half_seconds_and_kept_in_range() {
    let mut counter = FpsCounter::new(30, Duration::ZERO);
    counter.record(MS(100), MS(1));
    assert_eq!(counter.frames_per_second(), 0);
    counter.record(MS(500), MS(1));
    assert_eq!(counter.frames_per_second(), 4);
    counter.record(MS(2500), MS(1));
    assert_eq!(counter.frames_per_second(), 1);
    for _ in 0..100 {
        counter.record(MS(2600), MS(1));
    }
    counter.record(MS(3000), MS(1));
    assert_eq!(counter.frames_per_second(), 30);
}
