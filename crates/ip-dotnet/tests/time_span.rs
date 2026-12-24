//! The `TimeSpan` format of the video bar against what .NET 8 writes.

#![allow(clippy::unwrap_used)]

use std::time::Duration;

use ip_dotnet::format_time_span_clock;

const TABLE: &str = include_str!("data/time_span.tsv");

fn of_ticks(ticks: u64) -> Duration {
    const PER_SECOND: u64 = 10_000_000;
    let nanos = u32::try_from(ticks % PER_SECOND).unwrap() * 100;
    Duration::new(ticks / PER_SECOND, nanos)
}

#[test]
fn hours_wrap_at_a_day_and_milliseconds_are_cut_as_observed() {
    let rows = TABLE.lines().filter(|line| !line.starts_with('#'));
    let mut seen = 0;
    for row in rows {
        let (ticks, written) = row.split_once('\t').unwrap();
        let time = of_ticks(ticks.parse().unwrap());
        assert_eq!(format_time_span_clock(time), written, "{ticks} ticks");
        seen += 1;
    }
    assert!(seen > 15);
}
