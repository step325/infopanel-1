//! DateTime.ToString(format, culture) against .NET 8 with ICU (observed).

// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(clippy::panic)]

mod common;
mod date_support;

use std::collections::HashMap;

use ip_dotnet::{DateTimeCulture, format_date_time, is_valid_date_format};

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
