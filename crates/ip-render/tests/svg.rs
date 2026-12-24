//! SVG files that must not reach outside themselves. Profiles are shared between people,
//! so the pictures they carry are not trusted.

#![allow(clippy::unwrap_used)]

mod common;
mod image_common;

use std::path::{Path, PathBuf};

use image_common::{BLACK, BLUE, Studio, file_image, pixel, solid};
use ip_model::DisplayItem;

/// Writes an SVG of 20 by 20, long enough to be taken for one.
fn svg(name: &str, body: &str) -> PathBuf {
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" \
         width=\"20\" height=\"20\"><!--{}-->{body}</svg>",
        " ".repeat(512),
    );
    let file = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::write(&file, svg).unwrap();
    file
}

fn svg_with_image(name: &str, href: &str) -> PathBuf {
    let image = format!("<image width=\"20\" height=\"20\" xlink:href=\"{href}\"/>");
    svg(name, &image)
}

const SQUARE: &str = "<rect width=\"20\" height=\"20\" fill=\"#0000ff\"/>";

/// A square inside `depth` groups.
fn nested(depth: usize) -> PathBuf {
    let open = "<g opacity=\"0.999\">".repeat(depth);
    let body = format!("{open}{SQUARE}{}", "</g>".repeat(depth));
    svg(&format!("nested{depth}.svg"), &body)
}

fn shown(file: &Path) -> ([u8; 4], usize) {
    let mut studio = Studio::new();
    let mut item = file_image("unused");
    item.image.relative_path = false;
    item.image.file_path = Some(file.to_string_lossy().into_owned());
    let drawn = studio.loaded(&[DisplayItem::Image(item)]);
    let errors = studio.renderer.take_image_errors().len();
    (pixel(&drawn, 10, 10), errors)
}

#[test]
fn a_file_named_inside_an_svg_is_not_read() {
    let secret = Path::new(env!("CARGO_TARGET_TMPDIR")).join("secret.png");
    std::fs::write(&secret, solid(BLUE)).unwrap();
    let file = svg_with_image("reading.svg", &secret.to_string_lossy());
    assert_eq!(shown(&file), (BLACK, 0));
}

#[test]
fn a_malformed_data_address_is_only_left_out() {
    let file = svg_with_image("malformed.svg", "data:image/png;base64,@@@");
    assert_eq!(shown(&file), (BLACK, 0));
}

/// Each level takes some of the stack of whoever reads and draws the file: too many
/// would end the program.
#[test]
fn a_file_nested_too_deeply_is_refused_and_ends_nothing() {
    for depth in [1000, 100_000] {
        assert_eq!(shown(&nested(depth)), (BLACK, 1), "{depth}");
    }
    // The same through references, with a flat file.
    let mut chain = format!("<defs><g id=\"u0\">{SQUARE}</g>");
    for i in 1..1000 {
        let before = i - 1;
        chain += &format!("<g id=\"u{i}\"><use xlink:href=\"#u{before}\"/></g>");
    }
    chain += "</defs><use xlink:href=\"#u999\"/>";
    assert_eq!(shown(&svg("chain.svg", &chain)), (BLACK, 1));
    assert_eq!(shown(&nested(60)).1, 0);
}
