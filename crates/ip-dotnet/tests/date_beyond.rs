//! Where this crate adds to .NET or parts from it: typed errors, no panic on nonsense
//! input, whole characters. Which formats are refused is observed in `date_format.rs`;
//! the variants are ours.

use std::borrow::Cow;

use ip_dotnet::{Calendar, DateFormatError, DateTimeCulture, DateTimeValue, DayOfWeek};
use ip_dotnet::{format_date_time, is_valid_date_format};

const VALUE: DateTimeValue = DateTimeValue {
    year: 2026,
    month: 12,
    day: 24,
    hour: 15,
    minute: 7,
    second: 9,
    ticks: 0,
    day_of_week: DayOfWeek::Thursday,
    offset_minutes: 60,
};

fn error(format: &str) -> Option<DateFormatError> {
    format_date_time(&VALUE, format, &DateTimeCulture::INVARIANT).err()
}

#[test]
fn each_refusal_has_its_own_variant() {
    assert_eq!(error("q"), Some(DateFormatError::UnknownStandard('q')));
    assert_eq!(error("'abc"), Some(DateFormatError::UnterminatedQuote));
    assert_eq!(error("abc\\"), Some(DateFormatError::TrailingBackslash));
    assert_eq!(error("d%"), Some(DateFormatError::MisplacedPercent));
    assert_eq!(error("ffffffff"), Some(DateFormatError::FractionTooLong));
}

/// A system locale may carry a broken pattern; .NET would throw while formatting.
#[test]
fn a_broken_culture_pattern_is_reported() {
    let culture = DateTimeCulture {
        short_date_pattern: Cow::Borrowed("dd'"),
        ..DateTimeCulture::INVARIANT
    };
    let result = format_date_time(&VALUE, "d", &culture);
    assert_eq!(result, Err(DateFormatError::UnterminatedQuote));
}

/// No .NET `DateTime` can hold these; the text is meaningless but nothing breaks.
#[test]
fn fields_out_of_range_never_panic() {
    let broken = DateTimeValue {
        year: u16::MAX,
        month: 0,
        day: u8::MAX,
        hour: u8::MAX,
        minute: u8::MAX,
        second: u8::MAX,
        ticks: u32::MAX,
        day_of_week: DayOfWeek::Sunday,
        offset_minutes: i16::MIN,
    };
    let formats = [
        "d",
        "U",
        "MMMM dd yyyy HH:mm:ss.fffffff zzz",
        "h t",
        "%F",
        "%z",
    ];
    for month in [0, 13, u8::MAX] {
        let value = DateTimeValue { month, ..broken };
        for format in formats {
            for calendar in [
                Calendar::Gregorian,
                Calendar::ThaiBuddhist,
                Calendar::Persian,
                Calendar::UmAlQura,
            ] {
                let culture = DateTimeCulture {
                    calendar,
                    ..DateTimeCulture::EN_US
                };
                assert!(format_date_time(&value, format, &culture).is_ok());
            }
        }
    }
}

fn under(calendar: Calendar, value: &DateTimeValue, format: &str) -> Option<String> {
    let culture = DateTimeCulture {
        calendar,
        ..DateTimeCulture::INVARIANT
    };
    format_date_time(value, format, &culture).ok()
}

/// .NET switches `U` to the Gregorian calendar and loads the names that the culture has
/// for it (observed with th-TH). The year is the same here; the names stay those of the
/// culture's own calendar, which is the one difference.
#[test]
fn the_universal_full_format_is_gregorian_in_every_calendar() {
    let gregorian = under(Calendar::Gregorian, &VALUE, "U");
    assert_eq!(under(Calendar::ThaiBuddhist, &VALUE, "U"), gregorian);
    assert_eq!(under(Calendar::Persian, &VALUE, "U"), gregorian);
    assert_eq!(under(Calendar::UmAlQura, &VALUE, "U"), gregorian);
}

/// The table of Persian new years covers 1800 to 2300; .NET goes further.
#[test]
fn a_date_outside_the_persian_table_stays_gregorian() {
    for year in [1, 1799, 2301, 9999] {
        let value = DateTimeValue { year, ..VALUE };
        let text = under(Calendar::Persian, &value, "yyyy-MM-dd");
        assert_eq!(text, Some(format!("{year:04}-12-24")));
    }
}

/// .NET counts Um al-Qura dates from 30 April 1900 to 16 November 2077 and throws
/// outside (observed); the crate keeps the Gregorian date there.
#[test]
fn a_date_outside_the_um_al_qura_table_stays_gregorian() {
    let days = [
        (1, 1, 1),
        (1900, 4, 29),
        (2077, 11, 17),
        (2077, 12, 31),
        (9999, 12, 31),
    ];
    for (year, month, day) in days {
        let value = DateTimeValue {
            year,
            month,
            day,
            ..VALUE
        };
        let text = under(Calendar::UmAlQura, &value, "yyyy-MM-dd");
        assert_eq!(text, Some(format!("{year:04}-{month:02}-{day:02}")));
    }
}

#[test]
fn a_very_long_year_does_not_hit_the_limits_of_the_formatter() {
    let format = "y".repeat(100_000);
    assert!(is_valid_date_format(&format));
    let text = format_date_time(&VALUE, &format, &DateTimeCulture::INVARIANT);
    assert_eq!(text.map(|t| t.len()), Ok(100_000));
}

/// .NET cuts AM and PM to one UTF-16 unit for `t`, so a designator outside the BMP loses
/// half of its character (observed with the Adlam cultures: `Dates <dir> 300 all`). A
/// `String` cannot hold half a character: the whole one is written, on purpose.
#[test]
fn a_designator_outside_the_bmp_keeps_its_whole_first_character() {
    let culture = DateTimeCulture {
        pm_designator: Cow::Borrowed("\u{1e907}\u{1e944}"),
        ..DateTimeCulture::INVARIANT
    };
    let text = format_date_time(&VALUE, "%t", &culture);
    assert_eq!(text, Ok("\u{1e907}".to_owned()));
}
