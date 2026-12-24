//! Where this crate adds to .NET or parts from it: typed errors, no panic on nonsense
//! input, whole characters. Which formats are refused is observed in `date_format.rs`;
//! the variants are ours.

use std::borrow::Cow;

use ip_dotnet::{
    DateFormatError, DateTimeCulture, DateTimeValue, DayOfWeek, format_date_time,
    is_valid_date_format,
};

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
            assert!(format_date_time(&value, format, &DateTimeCulture::EN_US).is_ok());
        }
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
