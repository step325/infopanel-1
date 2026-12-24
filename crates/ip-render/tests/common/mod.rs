//! Shared by the tests: the data written by `tools/oracle/render` and a frame context.
//!
//! The references depend on the fonts installed on the machine that made them;
//! `assert_fonts` tells when they are not the same.

#![allow(dead_code, clippy::unwrap_used)]

use std::fs;
use std::path::PathBuf;
use std::sync::LazyLock;
use std::time::Duration;

use ip_dotnet::{DateTimeValue, DayOfWeek};
use ip_eval::{Locale, TextContext};
use ip_render::{ChartClock, FontChoice, FontLibrary, FrameContext, Pixels, compare};
use ip_sensors::{History, Snapshot};

pub fn data_in(folder: &str, name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data")
        .join(folder)
        .join(name)
}

pub fn data(name: &str) -> PathBuf {
    data_in("text", name)
}

/// The rows of a tab separated file, without comments.
pub fn rows(name: &str) -> Vec<Vec<String>> {
    rows_in("text", name)
}

pub fn rows_in(folder: &str, name: &str) -> Vec<Vec<String>> {
    let text = fs::read_to_string(data_in(folder, name)).unwrap();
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

/// The side of the profile whose frame at `scale` is `side` pixels: the oracles of the
/// halved scenes draw into a bitmap of the size of the row.
pub fn full(side: &str, scale: &str) -> i32 {
    (number::<f32>(side) / number::<f32>(scale)) as i32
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

/// A history nobody fills, for the frames without charts.
static NO_HISTORY: LazyLock<History> = LazyLock::new(|| History::new(Duration::MAX));

pub fn context<'a>(snapshot: &'a Snapshot, locale: &'a Locale) -> FrameContext<'a> {
    FrameContext {
        text: TextContext {
            snapshot,
            locale,
            now: NOW,
        },
        utc_millis: 0,
        scale: 1.0,
        charts: ChartClock {
            history: &NO_HISTORY,
            now: Duration::ZERO,
            frame_rate: 15,
            preview: true,
        },
    }
}

/// Channels may differ by this much before a pixel counts as different.
const CHANNEL_TOLERANCE: u8 = 2;

/// What a scene may differ by: pixels over the tolerance, and the worst channel.
#[derive(Clone, Copy)]
pub struct Budget {
    pub pixels: usize,
    pub max_delta: u8,
}

/// Compares a frame with the reference `<name>.png` of a folder. When it differs by more
/// than the budget, writes the frame and the difference beside the build and says so.
#[allow(clippy::print_stdout)]
pub fn mismatch(folder: &str, name: &str, actual: &Pixels, budget: Budget) -> Option<String> {
    let reference = fs::read(data_in(folder, &format!("{name}.png"))).unwrap();
    let reference = Pixels::from_png(&reference).unwrap();
    let comparison = compare(&reference, actual, CHANNEL_TOLERANCE).unwrap();
    println!(
        "{name}: max {}, mean {:.4}, over tolerance {}",
        comparison.max_delta, comparison.mean_delta, comparison.different
    );
    if comparison.different <= budget.pixels && comparison.max_delta <= budget.max_delta {
        return None;
    }
    let out = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    let actual_png = out.join(format!("{name}-actual.png"));
    fs::write(actual_png, actual.to_png().unwrap()).unwrap();
    let diff = comparison.diff.to_png().unwrap();
    fs::write(out.join(format!("{name}-diff.png")), diff).unwrap();
    Some(format!(
        "{name}: {} pixels, worst {} ({})",
        comparison.different,
        comparison.max_delta,
        out.display()
    ))
}
