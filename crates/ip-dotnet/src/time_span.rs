//! `TimeSpan.ToString` with the one format the program uses.

use std::time::Duration;

/// Writes `time` as `$"{time:hh\\:mm\\:ss\\.fff}"` does for a `TimeSpan` of .NET 8: the
/// parts of the span, so the hours start again at 0 after a day, and the milliseconds
/// cut and not rounded.
pub fn format_time_span_clock(time: Duration) -> String {
    let seconds = time.as_secs();
    let hours = seconds / 3600 % 24;
    let minutes = seconds / 60 % 60;
    let (seconds, millis) = (seconds % 60, time.subsec_millis());
    format!("{hours:02}:{minutes:02}:{seconds:02}.{millis:03}")
}
