//! SVG files that must not reach outside themselves. Profiles are shared between people,
//! so the pictures they carry are not trusted.

#![allow(clippy::unwrap_used)]

mod common;
mod image_common;

use std::path::{Path, PathBuf};

use image_common::{BLACK, BLUE, Studio, file_image, pixel, solid, web_image};
use ip_model::DisplayItem;
use ip_render::Rendered;
use skia_safe::{FontMgr, FontStyle};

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
    let (drawn, errors) = frame(file);
    (pixel(&drawn, 10, 10), errors)
}

fn frame(file: &Path) -> (Rendered, usize) {
    let mut studio = Studio::new();
    let mut item = file_image("unused");
    item.image.relative_path = false;
    item.image.file_path = Some(file.to_string_lossy().into_owned());
    let drawn = studio.loaded(&[DisplayItem::Image(item)]);
    let errors = studio.renderer.take_image_errors().len();
    (drawn, errors)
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

/// Each level takes some of the stack and of the memory of whoever reads and draws the
/// file: all of that is in the helper, which gives a picture or an error and no more.
#[test]
fn a_file_nested_too_deeply_ends_nothing() {
    for depth in [1000, 100_000] {
        let shown = shown(&nested(depth));
        assert!(
            shown == (BLUE, 0) || shown == (BLACK, 1),
            "{depth}: {shown:?}"
        );
    }
    // The same through references, with a flat file.
    let mut chain = format!("<defs><g id=\"u0\">{SQUARE}</g>");
    for i in 1..1000 {
        let before = i - 1;
        chain += &format!("<g id=\"u{i}\"><use xlink:href=\"#u{before}\"/></g>");
    }
    chain += "</defs><use xlink:href=\"#u999\"/>";
    let shown_chain = shown(&svg("chain.svg", &chain));
    assert!(
        shown_chain == (BLUE, 0) || shown_chain == (BLACK, 1),
        "{shown_chain:?}"
    );
    assert_eq!(shown(&nested(60)), (BLUE, 0));
}

/// Three masks, each inside the one before: `usvg` or `resvg` takes all of its stack on
/// it, and ends the helper only.
#[test]
fn a_circle_of_masks_costs_at_most_its_picture() {
    let masks: String = (0..3)
        .map(|i| {
            let next = (i + 1) % 3;
            format!(
                "<mask id=\"c{i}\"><rect width=\"20\" height=\"20\" mask=\"url(#c{next})\"/></mask>"
            )
        })
        .collect();
    let body = masks + "<rect width=\"20\" height=\"20\" mask=\"url(#c0)\"/>";
    let _ = shown(&svg("round.svg", &body));
    assert_eq!(shown(&svg("after.svg", SQUARE)), (BLUE, 0));
}

/// The failure is kept: the address is not asked for again at every frame.
#[test]
fn without_a_reader_an_svg_fails_once() {
    let url = "http://example.test/square.svg";
    let mut studio = Studio::without_svg_reader();
    let file = svg("unread.svg", SQUARE);
    studio.web.serve(url, std::fs::read(file).unwrap());
    let items = [DisplayItem::Image(web_image(url))];
    studio.loaded(&items);
    for second in 1..4 {
        studio.at(second, &items);
        studio.settle();
    }
    let errors = studio.renderer.take_image_errors();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].reason, "no SVG reader is set");
    assert_eq!(studio.web.calls(), 1);
}

/// A text that names no family takes the one Skia would take.
#[test]
fn a_text_without_a_family_takes_that_of_skia() {
    let face = FontMgr::new().legacy_make_typeface(None, FontStyle::normal());
    let family = face.unwrap().family_name();
    let text = |name: &str, attribute: &str| {
        let body = format!("<text y=\"15\" fill=\"#ffffff\" {attribute}>Ag1</text>");
        frame(&svg(name, &body)).0.frame.data().to_vec()
    };
    let named = text("named.svg", &format!("font-family=\"{family}\""));
    assert_eq!(text("unnamed.svg", ""), named, "{family}");
}

/// A big drawing is drawn: nothing weighs what a file holds.
#[test]
fn many_shapes_that_share_a_gradient_are_drawn() {
    let stops = "<stop stop-color=\"#0000ff\"/>".repeat(30);
    let shapes = SQUARE.replace(" fill=\"#0000ff\"", "").repeat(40_000);
    let body = format!(
        "<linearGradient id=\"g\">{stops}</linearGradient><g fill=\"url(#g)\">{shapes}</g>"
    );
    assert_eq!(shown(&svg("shared.svg", &body)), (BLUE, 0));
}
