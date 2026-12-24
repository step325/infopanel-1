//! DateTime.ToString(format, culture) against .NET 8 with ICU (observed).

// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(clippy::panic)]

mod common;
mod date_support;

use std::collections::HashMap;

use ip_dotnet::{Calendar, DateTimeCulture, DateTimeValue, DayOfWeek};
use ip_dotnet::{format_date_time, is_valid_date_format};

/// Compares every cell of a table, both the text and whether .NET accepts the format.
fn check(table: &str) {
    let rows = common::rows(table);
    let moments: Vec<_> = rows
        .iter()
        .filter(|r| r[0] == "@")
        .map(|r| date_support::moment(r))
        .collect();
    let mut cultures = HashMap::new();
    let mut failures = Vec::new();
    for row in rows.iter().filter(|r| r[0] != "@") {
        let (name, format) = (&row[0], &row[1]);
        let culture = cultures
            .entry(name.clone())
            .or_insert_with(|| date_support::culture(name));
        assert_eq!(row.len(), 2 + moments.len(), "{format:?}");
        for (value, expected) in moments.iter().zip(&row[2..]) {
            let expected = expected.strip_prefix('=');
            let ours = format_date_time(value, format, culture).ok();
            let valid = is_valid_date_format(format);
            if ours.as_deref() != expected || valid != expected.is_some() {
                failures.push(format!(
                    "{name:?} {format:?} {value:?}: .NET {expected:?}, ours {ours:?} {valid}"
                ));
            }
        }
    }
    let shown = failures.iter().take(15).cloned().collect::<Vec<_>>();
    assert!(
        failures.is_empty(),
        "{} differences:\n{}",
        failures.len(),
        shown.join("\n")
    );
}

#[test]
fn every_specifier_and_edge_value_matches_the_oracle() {
    check("date_format.tsv");
}

#[test]
fn every_month_and_weekday_name_matches_the_oracle() {
    check("date_calendar.tsv");
}

#[test]
fn random_formats_match_the_oracle() {
    check("date_random.tsv");
}

/// th-TH and fa-IR, whose own calendars are not the Gregorian one.
#[test]
fn other_calendars_match_the_oracle() {
    check("date_other_calendars.tsv");
}

/// ar-SA, inside the range of its Um al-Qura calendar.
#[test]
fn the_um_al_qura_calendar_matches_the_oracle() {
    check("date_um_al_qura.tsv");
}

/// The first and the last day of every month that .NET supports.
#[test]
fn every_um_al_qura_month_matches_the_oracle() {
    let culture = DateTimeCulture {
        calendar: Calendar::UmAlQura,
        ..DateTimeCulture::INVARIANT
    };
    let show = |day: &str| {
        let part = |i: usize| day.split('-').nth(i).unwrap().parse::<u16>().unwrap();
        let value = DateTimeValue {
            year: part(0),
            month: u8::try_from(part(1)).unwrap(),
            day: u8::try_from(part(2)).unwrap(),
            hour: 12,
            minute: 0,
            second: 0,
            ticks: 0,
            day_of_week: DayOfWeek::Sunday,
            offset_minutes: 0,
        };
        format_date_time(&value, "yyyy-MM-dd", &culture).ok()
    };
    for row in common::rows("um_al_qura_months.tsv") {
        let (year, month): (u16, u8) = (row[0].parse().unwrap(), row[1].parse().unwrap());
        let length: u8 = row[4].parse().unwrap();
        let first = format!("{year:04}-{month:02}-01");
        let last = format!("{year:04}-{month:02}-{length:02}");
        assert_eq!(show(&row[2]), Some(first), "{row:?}");
        assert_eq!(show(&row[3]), Some(last), "{row:?}");
    }
}

/// Every Persian new year of the table, and the last day of the year before it.
#[test]
fn every_persian_new_year_matches_the_oracle() {
    let culture = DateTimeCulture {
        calendar: Calendar::Persian,
        ..DateTimeCulture::INVARIANT
    };
    let show = |year, day| {
        let value = DateTimeValue {
            year,
            month: 3,
            day,
            hour: 12,
            minute: 0,
            second: 0,
            ticks: 0,
            day_of_week: DayOfWeek::Sunday,
            offset_minutes: 0,
        };
        format_date_time(&value, "yyyy-MM-dd", &culture).ok()
    };
    for (index, row) in common::rows("persian_new_year.tsv").iter().enumerate() {
        let year: u16 = row[0].parse().unwrap();
        let day: u8 = row[1].parse().unwrap();
        let new_year = format!("{:04}-01-01", year - 621);
        assert_eq!(show(year, day), Some(new_year), "{year}");
        // The year before the first one is outside the table.
        if index > 0 {
            let last = format!("{:04}-12-{}", year - 622, row[2]);
            assert_eq!(show(year, day - 1), Some(last), "{year}");
        }
    }
}

#[test]
fn every_preset_matches_the_oracle_culture() {
    let presets = [
        ("", DateTimeCulture::INVARIANT),
        ("en-US", DateTimeCulture::EN_US),
        ("it-IT", DateTimeCulture::IT_IT),
        ("de-DE", DateTimeCulture::DE_DE),
        ("fr-FR", DateTimeCulture::FR_FR),
    ];
    for (name, preset) in presets {
        assert_eq!(preset, date_support::culture(name), "culture {name:?}");
    }
}
