//! The local date and time, which clocks, calendars and the log show. On Windows the
//! system gives them, as it does to `DateTime.Now`.

use std::time::{SystemTime, UNIX_EPOCH};

use ip_dotnet::{DateTimeValue, DayOfWeek};

const DAYS: [DayOfWeek; 7] = [
    DayOfWeek::Sunday,
    DayOfWeek::Monday,
    DayOfWeek::Tuesday,
    DayOfWeek::Wednesday,
    DayOfWeek::Thursday,
    DayOfWeek::Friday,
    DayOfWeek::Saturday,
];

/// The local time as a system hands it over.
pub(crate) struct Moment {
    pub(crate) year: i32,
    pub(crate) month: i32,
    pub(crate) day: i32,
    pub(crate) hour: i32,
    pub(crate) minute: i32,
    pub(crate) second: i32,
    /// Fraction of the second, in ticks of 100 nanoseconds.
    pub(crate) ticks: u32,
    /// 0 for Sunday.
    pub(crate) weekday: i32,
    /// Local time minus universal time.
    pub(crate) offset_minutes: i32,
}

/// The parts of a moment, as .NET holds them.
fn value(moment: Moment) -> DateTimeValue {
    let byte = |value: i32| u8::try_from(value).unwrap_or(0);
    let day = usize::try_from(moment.weekday).unwrap_or(0);
    DateTimeValue {
        year: u16::try_from(moment.year).unwrap_or(1),
        month: byte(moment.month),
        day: byte(moment.day),
        hour: byte(moment.hour),
        minute: byte(moment.minute),
        second: byte(moment.second),
        ticks: moment.ticks.min(9_999_999),
        day_of_week: DAYS[day % DAYS.len()],
        offset_minutes: i16::try_from(moment.offset_minutes).unwrap_or(0),
    }
}

#[cfg(not(windows))]
fn parts(at: &jiff::ZonedDateTime) -> Moment {
    Moment {
        year: at.year().into(),
        month: at.month().into(),
        day: at.day().into(),
        hour: at.hour().into(),
        minute: at.minute().into(),
        second: at.second().into(),
        ticks: u32::try_from(at.subsec_nanosecond() / 100).unwrap_or(0),
        weekday: at.weekday().to_sunday_zero_offset().into(),
        offset_minutes: at.offset().seconds() / 60,
    }
}

/// The local date and time now.
pub fn local_now() -> DateTimeValue {
    #[cfg(windows)]
    {
        value(crate::system::local_time())
    }
    #[cfg(not(windows))]
    {
        value(parts(&jiff::ZonedDateTime::now()))
    }
}

/// The local date and time of the moment `at`, such as that a file was written; now if
/// the system cannot say.
pub fn local_at(at: SystemTime) -> DateTimeValue {
    #[cfg(windows)]
    {
        crate::system::local_time_of(at).map_or_else(local_now, value)
    }
    #[cfg(not(windows))]
    {
        let found = jiff::ZonedDateTime::try_from(at).ok();
        found.map_or_else(local_now, |found| value(parts(&found)))
    }
}

/// Milliseconds of universal time, which scrolling text follows.
pub fn utc_millis() -> i64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |since| {
        i64::try_from(since.as_millis()).unwrap_or(i64::MAX)
    })
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, UNIX_EPOCH};

    use super::{local_at, local_now};

    /// Noon of 1 July 2024 is in July wherever this computer is.
    #[test]
    fn a_moment_is_told_in_local_time() {
        let at = UNIX_EPOCH + Duration::from_secs(1_719_835_200);
        let local = local_at(at);
        assert_eq!((local.year, local.month), (2024, 7));
        assert!((1..=2).contains(&local.day));
    }

    #[test]
    fn now_is_a_date_with_an_offset_of_the_world() {
        let now = local_now();
        assert!(now.year >= 2026 && (1..=12).contains(&now.month));
        assert!((-14 * 60..=14 * 60).contains(&now.offset_minutes));
    }

    #[cfg(not(windows))]
    #[test]
    fn the_parts_of_a_moment_are_those_of_its_own_offset() {
        use ip_dotnet::DayOfWeek;

        let parsed = "2026-12-24T23:05:07.1234567-01:30[-01:30]".parse();
        let Ok(moment) = parsed else {
            unreachable!("a fixed text");
        };
        let value = super::value(super::parts(&moment));
        assert_eq!((value.year, value.month, value.day), (2026, 12, 24));
        assert_eq!((value.hour, value.minute, value.second), (23, 5, 7));
        assert_eq!(value.ticks, 1_234_567);
        assert_eq!(value.day_of_week, DayOfWeek::Thursday);
        assert_eq!(value.offset_minutes, -90);
    }
}
