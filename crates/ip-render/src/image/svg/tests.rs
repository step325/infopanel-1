//! The natural size against the `CullRect` that `tools/oracle/images` reads from
//! `Svg.Skia` for every SVG of the test assets.

use std::fs;
use std::path::PathBuf;

use super::Drawing;

fn images() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/images")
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
        let found = Drawing::load(&bytes).map(|drawing| drawing.size());
        if found != Ok(expected) {
            wrong.push(format!("{}: {expected:?}, found {found:?}", fields[0]));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_file_over_the_limit_is_refused() {
    let mut bytes = b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>".to_vec();
    bytes.resize(super::LARGEST + 1, b' ');
    assert!(Drawing::load(&bytes).is_err());
}
