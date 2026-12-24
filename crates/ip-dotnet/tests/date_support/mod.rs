//! Turns the rows of the date tables (all observed, `tools/oracle/dates`) into values.

// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(clippy::unwrap_used, clippy::panic)]

use std::borrow::Cow;

use ip_dotnet::{Calendar, DateTimeCulture, DateTimeValue, DayOfWeek};

use crate::common;

const DAYS: [DayOfWeek; 7] = [
    DayOfWeek::Sunday,
    DayOfWeek::Monday,
    DayOfWeek::Tuesday,
    DayOfWeek::Wednesday,
    DayOfWeek::Thursday,
    DayOfWeek::Friday,
    DayOfWeek::Saturday,
];

/// The value described by an `@` row.
pub fn moment(row: &[String]) -> DateTimeValue {
    let n: Vec<i64> = row[1..].iter().map(|f| f.parse().unwrap()).collect();
    let small = |i: usize| u8::try_from(n[i]).unwrap();
    DateTimeValue {
        year: u16::try_from(n[0]).unwrap(),
        month: small(1),
        day: small(2),
        hour: small(3),
        minute: small(4),
        second: small(5),
        ticks: u32::try_from(n[6]).unwrap(),
        day_of_week: DAYS[usize::try_from(n[7]).unwrap()],
        offset_minutes: i16::try_from(n[8]).unwrap(),
    }
}

/// The culture the oracle describes under this name.
pub fn culture(name: &str) -> DateTimeCulture {
    let rows = common::rows("date_cultures.tsv");
    let values = |field: &str| -> Vec<Cow<'static, str>> {
        let row = rows.iter().find(|r| r[0] == name && r[1] == field);
        let row = row.unwrap_or_else(|| panic!("no {field} for {name:?}"));
        row[2..].iter().map(|v| Cow::Owned(v.clone())).collect()
    };
    let one = |field: &str| values(field).remove(0);
    let calendar = match one("calendar").as_ref() {
        "GregorianCalendar" => Calendar::Gregorian,
        "ThaiBuddhistCalendar" => Calendar::ThaiBuddhist,
        "PersianCalendar" => Calendar::Persian,
        "UmAlQuraCalendar" => Calendar::UmAlQura,
        other => panic!("no calendar {other}"),
    };
    let week = |field: &str| <[_; 7]>::try_from(values(field)).unwrap();
    let year = |field: &str| <[_; 12]>::try_from(values(field)).unwrap();
    DateTimeCulture {
        calendar,
        day_names: week("day_names"),
        abbreviated_day_names: week("abbreviated_day_names"),
        month_names: year("month_names"),
        month_genitive_names: year("month_genitive_names"),
        abbreviated_month_names: year("abbreviated_month_names"),
        abbreviated_month_genitive_names: year("abbreviated_month_genitive_names"),
        am_designator: one("am_designator"),
        pm_designator: one("pm_designator"),
        era_name: one("era_name"),
        date_separator: one("date_separator"),
        time_separator: one("time_separator"),
        short_date_pattern: one("short_date_pattern"),
        long_date_pattern: one("long_date_pattern"),
        short_time_pattern: one("short_time_pattern"),
        long_time_pattern: one("long_time_pattern"),
        full_date_time_pattern: one("full_date_time_pattern"),
        month_day_pattern: one("month_day_pattern"),
        year_month_pattern: one("year_month_pattern"),
    }
}
