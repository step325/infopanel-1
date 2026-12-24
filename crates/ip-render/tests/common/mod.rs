//! Shared by the tests: the data written by `tools/oracle/render` and a frame context.
//!
//! The references depend on the fonts installed on the machine that made them;
//! `assert_fonts` tells when they are not the same.

#![allow(dead_code, clippy::unwrap_used)]

use std::fs;
use std::path::PathBuf;

use ip_dotnet::{DateTimeValue, DayOfWeek};
use ip_eval::{Locale, TextContext};
use ip_render::{FontChoice, FontLibrary, FrameContext};
use ip_sensors::Snapshot;

pub fn data(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/text")
        .join(name)
}

/// The rows of a tab separated file, without comments.
pub fn rows(name: &str) -> Vec<Vec<String>> {
    let text = fs::read_to_string(data(name)).unwrap();
    text.lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| line.split('\t').map(str::to_owned).collect())
        .collect()
}

pub fn number<T: std::str::FromStr>(text: &str) -> T
where
    T::Err: std::fmt::Debug,
{
    text.parse().unwrap()
}

/// The fonts of the references must be those installed here.
pub fn assert_fonts(fonts: &mut FontLibrary) {
    for row in rows("fonts.tsv") {
        let found = fonts.installed(&row[0], number(&row[1]), number(&row[2]), number(&row[3]));
        let found = found.map(|font| (font.glyph_count, font.units_per_em, font.file_length));
        assert_eq!(
            found,
            Some((number(&row[4]), number(&row[5]), number(&row[6]))),
            "font {} differs from the one of the references: run tools/oracle/render again",
            row[0]
        );
    }
}

pub fn choice<'a>(family: &'a str, style: &'a str) -> FontChoice<'a> {
    FontChoice {
        family,
        style,
        bold: false,
        italic: false,
    }
}

pub const NOW: DateTimeValue = DateTimeValue {
    year: 2026,
    month: 12,
    day: 24,
    hour: 14,
    minute: 5,
    second: 9,
    ticks: 0,
    day_of_week: DayOfWeek::Thursday,
    offset_minutes: 60,
};

pub fn context<'a>(snapshot: &'a Snapshot, locale: &'a Locale) -> FrameContext<'a> {
    FrameContext {
        text: TextContext {
            snapshot,
            locale,
            now: NOW,
        },
        utc_millis: 0,
        scale: 1.0,
    }
}
