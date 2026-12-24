//! The bar against what `tools/oracle/video-bar` draws with the original code.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use skia_safe::{Color, FontMgr};

use super::{Bar, draw, face};
use crate::image::draw::Placement;
use crate::surface::Surface;
use crate::{Pixels, compare};

fn data(name: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/video_bar");
    folder.join(name)
}

fn number<T: std::str::FromStr>(text: &str) -> T
where
    T::Err: std::fmt::Debug,
{
    text.parse().unwrap()
}

/// Draws one row of `cases.tsv` as the oracle does.
fn case(row: &[&str]) -> Pixels {
    let place = Placement {
        x: number(row[1]),
        y: number(row[2]),
        width: number(row[3]),
        height: number(row[4]),
        rotation: number(row[5]),
        flip_x: false,
        opacity: 1.0,
    };
    let bar = Bar {
        position: Duration::from_millis(number(row[6])),
        duration: Duration::from_millis(number(row[7])),
        frame_rate: number(row[8]),
        volume: number(row[9]),
        playing: row[10] == "Playing",
    };
    let mut surface = Surface::new(360, 260).unwrap();
    let canvas = surface.canvas();
    canvas.clear(Color::new(0xFF40_4040));
    draw(canvas, &FontMgr::new(), &place, &bar, number(row[11])).unwrap();
    Pixels::from_frame(&surface.frame().unwrap()).unwrap()
}

/// The cases whose line has no knob: the live ones, one not begun and one past its end.
const PLAIN: [&str; 4] = ["start", "past-the-end", "live", "connecting"];

/// Pixels over the tolerance and worst channel allowed. Text, shade, colors and places
/// are the same, but the icon of the volume is NOT checked here: the oracle ran without
/// the font `Segoe UI Emoji`, so every icon of it is the same empty box. Which icon is
/// chosen is checked as text, against `icons.tsv`. Only the round edges of the knob and of the line, which the two builds
/// of Skia antialias differently, take what was measured plus a fifth.
fn allowed(case: &str) -> (usize, u8) {
    match PLAIN.contains(&case) {
        true => (0, 3),
        false => (70, 33),
    }
}

#[test]
fn the_bar_of_every_case_looks_like_the_oracle_observed() {
    let table = fs::read_to_string(data("cases.tsv")).unwrap();
    let rows = table.lines().filter(|line| !line.starts_with('#'));
    let mut failed = Vec::new();
    let mut seen = 0;
    for row in rows {
        let row: Vec<&str> = row.split('\t').collect();
        let reference = fs::read(data(&format!("{}.png", row[0]))).unwrap();
        let reference = Pixels::from_png(&reference).unwrap();
        let found = compare(&reference, &case(&row), 3).unwrap();
        let (pixels, worst_allowed) = allowed(row[0]);
        if found.different > pixels || found.max_delta > worst_allowed {
            let (over, worst) = (found.different, found.max_delta);
            failed.push(format!("{}: {over} pixels, worst {worst}", row[0]));
        }
        seen += 1;
    }
    assert_eq!(seen, 12);
    assert!(failed.is_empty(), "{failed:#?}");
}

#[test]
fn the_icon_of_the_volume_is_the_one_the_oracle_chose() {
    let table = fs::read_to_string(data("icons.tsv")).unwrap();
    let mut seen = Vec::new();
    for row in table.lines().filter(|line| !line.starts_with('#')) {
        let (volume, code) = row.split_once('\t').unwrap();
        let code = u32::from_str_radix(code.strip_prefix("U+").unwrap(), 16).unwrap();
        let expected = char::from_u32(code).unwrap().to_string();
        assert_eq!(face::icon(number(volume)), expected, "volume {volume}");
        seen.push(number::<i32>(volume));
    }
    assert_eq!(seen, [0, 1, 32, 33, 65, 66, 100]);
}

#[test]
fn a_picture_too_narrow_or_too_wide_for_a_bar_is_no_failure() {
    let mut surface = Surface::new(8, 8).unwrap();
    let bar = Bar {
        position: Duration::ZERO,
        duration: Duration::ZERO,
        frame_rate: 30.0,
        volume: 0,
        playing: true,
    };
    for (width, rotation) in [
        (1, 0),
        (20, 0),
        (i32::MAX, 0),
        (10, i32::MAX),
        (10, i32::MIN),
    ] {
        let place = Placement {
            x: 0,
            y: 0,
            width,
            height: 10,
            rotation,
            flip_x: false,
            opacity: 1.0,
        };
        draw(surface.canvas(), &FontMgr::new(), &place, &bar, -1).unwrap();
    }
}
