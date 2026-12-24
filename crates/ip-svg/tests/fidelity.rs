//! What `Svg.Skia` does not read, or reads otherwise, hidden from `usvg` (observed with
//! `tools/oracle/images`).

#![allow(clippy::unwrap_used)]

mod common;

use common::{BLUE, CLEAR, GREEN, RED, document, draw, pixel, reader};
use ip_svg::{Picture, Request};

/// A red square of 10 by 10 with `attributes`, after `head`.
fn square(head: &str, attributes: &str) -> Picture {
    let body = format!("{head}<rect width=\"10\" height=\"10\" fill=\"#ff0000\" {attributes}/>");
    draw(&body).unwrap()
}

fn natural(text: &str) -> Picture {
    reader().draw(text.as_bytes(), Request::Natural).unwrap()
}

#[test]
fn a_view_box_without_a_side_counts_as_absent() {
    for view in ["0 0 0 0", "0 0 0 20", "0 0 30 0"] {
        let text = document("<rect width=\"30\" height=\"20\" fill=\"#ff0000\"/>");
        let text = text.replace("width=\"20\" height=\"20\"", &format!("viewBox=\"{view}\""));
        let picture = natural(&text);
        assert_eq!(picture.natural, (30, 20), "{view}");
        assert_eq!(pixel(&picture, 29, 19), RED, "{view}");
    }
}

#[test]
fn the_background_color_of_the_root_is_not_painted() {
    for written in [
        "style=\"background-color:#00ff00\"",
        "background-color=\"#00ff00\"",
    ] {
        let text = document("<rect width=\"10\" height=\"10\"/>");
        let text = text.replace("height=\"20\">", &format!("height=\"20\" {written}>"));
        assert_eq!(pixel(&natural(&text), 15, 15), CLEAR, "{written}");
    }
    let sheet = square("<style>svg{background-color:#00ff00}</style>", "");
    assert_eq!(pixel(&sheet, 15, 15), CLEAR);
}

#[test]
fn an_opacity_in_percent_is_not_read() {
    for name in ["opacity", "fill-opacity"] {
        let ways = [
            square("", &format!("{name}=\"50%\"")),
            square("", &format!("style=\"{name}: 50%\"")),
            square(&format!("<style>rect{{{name}:50%}}</style>"), ""),
        ];
        for found in ways {
            assert_eq!(pixel(&found, 5, 5), RED, "{name}");
        }
        let kept = square("", &format!("{name}=\"0.5\""));
        assert_eq!(pixel(&kept, 5, 5), [0, 0, 128, 128], "{name}");
    }
    let stroke = "stroke=\"#0000ff\" stroke-width=\"4\"";
    let found = square("", &format!("{stroke} stroke-opacity=\"50%\""));
    assert_eq!(pixel(&found, 10, 5), BLUE);
}

#[test]
fn a_filter_that_is_not_there_or_is_a_function_is_not_read() {
    for value in ["url(#nope)", "blur(3px)", "grayscale(1)", "url(#r)"] {
        let head = "<defs><rect id=\"r\" width=\"1\" height=\"1\"/></defs>";
        for attributes in [
            format!("filter=\"{value}\""),
            format!("style=\"filter:{value}\""),
        ] {
            assert_eq!(pixel(&square(head, &attributes), 5, 5), RED, "{value}");
        }
        let sheet = square(&format!("{head}<style>rect{{filter:{value}}}</style>"), "");
        assert_eq!(pixel(&sheet, 5, 5), RED, "{value}");
    }
    let flood = "<filter id=\"f\"><feFlood flood-color=\"#0000ff\"/></filter>";
    assert_eq!(pixel(&square(flood, "filter=\"url(#f)\""), 5, 5), BLUE);
}

/// Only the whole name of a declaration counts: not a part of another, nor a selector.
#[test]
fn a_property_is_known_by_its_whole_name() {
    let marked = square("", "style=\"x-opacity:50%;fill-opacity:0.5\"");
    assert_eq!(pixel(&marked, 5, 5), [0, 0, 128, 128]);
    // Renaming inside a selector would stop the rule from matching.
    let head = "<style>.filter:first-child, .opacity:first-child{fill:#00ff00}</style>";
    let body = format!("{head}<g><rect class=\"opacity\" width=\"10\" height=\"10\"/></g>");
    assert_eq!(pixel(&draw(&body).unwrap(), 5, 5), GREEN);
}

/// A reference to itself is ended by `usvg`, and the rest is drawn, as in the original.
#[test]
fn a_reference_to_itself_is_left_out_and_the_rest_drawn() {
    let square = "<rect width=\"10\" height=\"10\" fill=\"#ff0000\"/>";
    let used = format!("<g id=\"a\"><use xlink:href=\"#a\"/>{square}</g>");
    let masked = format!(
        "<mask id=\"m\"><rect width=\"20\" height=\"20\" fill=\"#ffffff\" mask=\"url(#m)\"/></mask>\
         <g mask=\"url(#m)\">{square}</g>"
    );
    for body in [used, masked] {
        assert_eq!(pixel(&draw(&body).unwrap(), 5, 5), RED, "{body}");
    }
}

/// An SVG inside an SVG is not read at all, whatever its address says it is.
#[test]
fn a_nested_svg_is_left_out() {
    let inner = document(common::SQUARE);
    for mime in ["image/svg+xml", "text/plain", ""] {
        let image = format!(
            "<image width=\"20\" height=\"20\" xlink:href=\"data:{mime};base64,{}\"/>",
            common::base64(inner.as_bytes())
        );
        let picture = draw(&image).unwrap();
        assert!(picture.pixels.iter().all(|&byte| byte == 0), "{mime}");
    }
}

/// The raster pictures a document carries are still shown: 2 by 2, red but for the blue
/// pixel at the bottom left.
#[test]
fn a_raster_picture_inside_an_svg_is_kept() {
    let png = "iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAIAAAD91JpzAAAAE0lEQVR42mP4z8AAREDw/z8DAwAd8AP9ueg5QQAAAABJRU5ErkJggg==";
    for mime in ["image/png", "text/plain", ""] {
        let image =
            format!("<image width=\"20\" height=\"20\" xlink:href=\"data:{mime};base64,{png}\"/>");
        let picture = draw(&image).unwrap();
        assert_eq!(pixel(&picture, 17, 2), RED, "{mime}");
        assert_eq!(pixel(&picture, 2, 17), BLUE, "{mime}");
    }
}

/// Known to differ: the original draws a PNG whose checksums are wrong (observed with
/// the scene `features` of `tools/oracle/images` as it first was), this leaves it out.
#[test]
fn a_raster_picture_with_wrong_checksums_is_left_out() {
    let png = "iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAIAAAD91JpzAAAAFklEQVR4nGP4z8AARAwMDP//MzAwAAAf7gP9y5pJpwAAAABJRU5ErkJggg==";
    let image =
        format!("<image width=\"20\" height=\"20\" xlink:href=\"data:image/png;base64,{png}\"/>");
    let picture = draw(&image).unwrap();
    assert!(picture.pixels.iter().all(|&byte| byte == 0));
}

/// A file named by a picture is not opened.
#[test]
fn a_file_named_by_an_svg_is_not_read() {
    let secret = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("secret.svg");
    std::fs::write(&secret, document(common::SQUARE)).unwrap();
    let image = format!(
        "<image width=\"20\" height=\"20\" xlink:href=\"{}\"/>",
        secret.display()
    );
    let picture = draw(&image).unwrap();
    assert!(picture.pixels.iter().all(|&byte| byte == 0));
}
