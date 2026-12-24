//! The natural size against the `CullRect` that `tools/oracle/images` reads from
//! `Svg.Skia` for every SVG of the test assets.

#![allow(clippy::unwrap_used)]

mod common;

use std::fs;
use std::path::PathBuf;

use common::reader;

/// The data of the oracle, shared with the drawing tests of `ip-render`.
fn images() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../ip-render/tests/data/images")
}

#[test]
fn the_natural_size_is_that_of_svg_skia_observed() {
    let folder = images().join("assets/00000000-0000-0000-0000-000000000000");
    let rows = fs::read_to_string(images().join("svg-sizes.tsv")).unwrap();
    let mut wrong = Vec::new();
    for row in rows.lines().filter(|row| !row.starts_with('#')) {
        let fields: Vec<&str> = row.split('\t').collect();
        // `LockedImage` truncates both sides of the `CullRect`.
        let side = |text: &str| text.parse::<f32>().unwrap() as i32;
        let expected = (side(fields[3]), side(fields[4]));
        let bytes = fs::read(folder.join(fields[0])).unwrap();
        let drawn = reader().draw(&bytes, ip_svg::Request::Natural);
        let found = drawn.map(|picture| picture.natural);
        let measured = reader().draw(&bytes, ip_svg::Request::Measure);
        let measured = measured.map(|picture| (picture.natural, picture.pixels.len()));
        if found != Ok(expected) || measured != Ok((expected, 0)) {
            wrong.push(format!("{}: {expected:?}, found {found:?}", fields[0]));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A glow as icons have them, on a large view box: drawn at its natural size it takes
/// more memory than the helper has, measuring it takes none of that.
#[test]
fn a_picture_too_heavy_at_its_natural_size_is_still_measured() {
    let glow = fs::read(images().join("glow.svg")).unwrap();
    let natural = reader().draw(&glow, ip_svg::Request::Natural);
    assert!(natural.unwrap_err().contains("crashed"));
    let measured = reader().draw(&glow, ip_svg::Request::Measure).unwrap();
    assert_eq!((measured.natural, measured.size), ((4096, 4096), (0, 0)));
    assert_eq!((measured.margins, measured.pixels.len()), ([0; 4], 0));
    let shown = reader()
        .draw(&glow, ip_svg::Request::Size(400, 400))
        .unwrap();
    assert_eq!(common::pixel(&shown, 200, 200), common::BLUE);
}
