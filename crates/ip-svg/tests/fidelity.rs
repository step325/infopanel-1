//! What `Svg.Skia` does not read, or reads otherwise, hidden from `usvg` (observed with
//! `tools/oracle/images`).

#![allow(clippy::unwrap_used)]

mod common;

use common::{document, read, reader};

/// The document read from a red square with `attributes`, after `head`.
fn square(head: &str, attributes: &str) -> String {
    let body = format!("{head}<rect width=\"10\" height=\"10\" fill=\"#dd2222\" {attributes}/>");
    read(&body).unwrap().document
}

#[test]
fn a_view_box_without_a_side_counts_as_absent() {
    for view in ["0 0 0 0", "0 0 0 20", "0 0 30 0"] {
        let text = document("<rect width=\"30\" height=\"20\" fill=\"#dd2222\"/>");
        let text = text.replace("width=\"20\" height=\"20\"", &format!("viewBox=\"{view}\""));
        let plain = reader().read(text.as_bytes()).unwrap();
        assert_eq!(plain.size, (30, 20), "{view}");
        assert!(
            plain.document.contains("#dd2222"),
            "{view}: {}",
            plain.document
        );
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
        let plain = reader().read(text.as_bytes()).unwrap();
        assert!(!plain.document.contains("#00ff00"), "{}", plain.document);
    }
    let sheet = square("<style>svg{background-color:#00ff00}</style>", "");
    assert!(!sheet.contains("#00ff00"), "{sheet}");
}

#[test]
fn an_opacity_in_percent_is_not_read() {
    let stroke = "stroke=\"#2222dd\"";
    for name in ["opacity", "fill-opacity", "stroke-opacity"] {
        let ways = [
            square("", &format!("{stroke} {name}=\"50%\"")),
            square("", &format!("{stroke} style=\"{name}: 50%\"")),
            square(&format!("<style>rect{{{name}:50%}}</style>"), stroke),
        ];
        for found in ways {
            assert!(!found.contains("opacity=\"0.5\""), "{name}: {found}");
        }
        let kept = square("", &format!("{stroke} {name}=\"0.5\""));
        assert!(kept.contains("opacity=\"0.5\""), "{name}: {kept}");
    }
}

#[test]
fn a_filter_that_is_not_there_or_is_a_function_is_not_read() {
    for value in ["url(#nope)", "blur(3px)", "grayscale(1)", "url(#r)"] {
        let head = "<defs><rect id=\"r\" width=\"1\" height=\"1\"/></defs>";
        for attributes in [
            format!("filter=\"{value}\""),
            format!("style=\"filter:{value}\""),
        ] {
            let found = square(head, &attributes);
            assert!(found.contains("#dd2222"), "{value}: {found}");
            assert!(!found.contains("filter"), "{value}: {found}");
        }
        let sheet = square(&format!("{head}<style>rect{{filter:{value}}}</style>"), "");
        assert!(!sheet.contains("filter"), "{value}: {sheet}");
    }
    let blur = "<filter id=\"f\"><feGaussianBlur stdDeviation=\"1\"/></filter>";
    let kept = square(blur, "filter=\"url(#f)\"");
    assert!(kept.contains("<filter"), "{kept}");
}

/// Only the whole name of a declaration counts: not a part of another, nor a selector.
#[test]
fn a_property_is_known_by_its_whole_name() {
    let marked = square("", "style=\"x-opacity:50%;fill-opacity:0.5\"");
    assert!(marked.contains("fill-opacity=\"0.5\""), "{marked}");
    // Renaming inside a selector would stop the rule from matching.
    let head = "<style>.filter:first-child, .opacity:first-child{fill:#00ff00}</style>";
    let body = format!("{head}<g><rect class=\"opacity\" width=\"10\" height=\"10\"/></g>");
    let found = read(&body).unwrap().document;
    assert!(found.contains("#00ff00"), "{found}");
}

/// A reference to itself is ended by `usvg`, and the rest is drawn, as in the original.
#[test]
fn a_reference_to_itself_is_left_out_and_the_rest_drawn() {
    let square = "<rect width=\"10\" height=\"10\" fill=\"#dd2222\"/>";
    let used = format!("<g id=\"a\"><use xlink:href=\"#a\"/>{square}</g>");
    let masked = format!(
        "<mask id=\"m\"><rect width=\"20\" height=\"20\" fill=\"#ffffff\" mask=\"url(#m)\"/></mask>\
         <g mask=\"url(#m)\">{square}</g>"
    );
    for body in [used, masked] {
        let found = read(&body).unwrap().document;
        assert!(found.contains("#dd2222"), "{found}");
    }
}
