//! SVG files that must not reach outside themselves. Profiles are shared between people,
//! so the pictures they carry are not trusted.

#![allow(clippy::unwrap_used)]

mod common;
mod image_common;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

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

/// A square seen through `levels` masks, each used inside the next `uses` times.
fn masked(name: &str, levels: usize, uses: usize, by_style: bool) -> PathBuf {
    let used = |level: usize| {
        let rect = "<rect width=\"20\" height=\"20\" fill=\"#ffffff\"";
        if by_style {
            format!("{rect} class=\"u{level}\"/>")
        } else {
            format!("{rect} mask=\"url(#m{level})\"/>")
        }
    };
    let mut body = String::new();
    for level in 0..levels {
        if by_style {
            body += &format!("<style>.u{level}{{mask:url(#m{level})}}</style>");
        }
        let inside = match level {
            0 => "<rect width=\"20\" height=\"20\" fill=\"#ffffff\"/>".to_owned(),
            _ => used(level - 1).repeat(uses),
        };
        body += &format!("<mask id=\"m{level}\">{inside}</mask>");
    }
    body += &used(levels - 1).replace("#ffffff", "#0000ff");
    svg(name, &body)
}

/// `usvg` writes a mask twice for every mask that holds it, so the time doubles at each
/// level: the drawing thread waited for it.
#[test]
fn references_that_grow_without_end_are_refused_at_once() {
    let files = [
        masked("chain28.svg", 28, 1, false),
        masked("chain900.svg", 900, 1, false),
        masked("styled28.svg", 28, 1, true),
        masked("fanned40.svg", 40, 2, false),
    ];
    for file in files {
        let started = Instant::now();
        assert_eq!(shown(&file), (BLACK, 1), "{file:?}");
        let taken = started.elapsed();
        assert!(taken < Duration::from_secs(5), "{file:?}: {taken:?}");
    }
    assert_eq!(shown(&masked("chain6.svg", 6, 1, false)), (BLUE, 0));
}

/// `usvg` only breaks the circles of one and two: a longer one took all of the stack.
#[test]
fn references_that_go_round_are_refused() {
    let body: String = (0..3)
        .map(|i| {
            let next = (i + 1) % 3;
            format!(
                "<mask id=\"c{i}\"><rect width=\"20\" height=\"20\" mask=\"url(#c{next})\"/></mask>"
            )
        })
        .collect();
    let body = body + "<rect width=\"20\" height=\"20\" mask=\"url(#c0)\"/>";
    assert_eq!(shown(&svg("round.svg", &body)), (BLACK, 1));
    // Through the paint the content of a pattern takes from above it.
    let body = painted("<rect width=\"1\" height=\"1\"/>");
    assert_eq!(shown(&svg("inherited.svg", &body)), (BLACK, 1));
    // Not when the content has a paint of its own, or is a marker, which `usvg` ends.
    let body = painted(SQUARE);
    assert_eq!(shown(&svg("own.svg", &body)), (BLUE, 0));
    let marker = "<marker id=\"k\"><path d=\"M0 0H1\"/></marker>";
    let body = format!("<g marker-end=\"url(#k)\">{marker}{SQUARE}</g>");
    assert_eq!(shown(&svg("marked.svg", &body)), (BLUE, 0));
}

/// A square in a group painted with a pattern, which is written inside the group.
fn painted(tile: &str) -> String {
    let square = SQUARE.replace(" fill=\"#0000ff\"", "");
    let pattern = format!("<pattern id=\"p\" width=\"1\" height=\"1\">{tile}</pattern>");
    format!("<g fill=\"url(#p)\">{pattern}{square}</g>")
}

/// A big drawing whose shapes all take one paint is not mistaken for one that grows.
#[test]
fn many_shapes_that_share_a_gradient_are_drawn() {
    let stops = "<stop stop-color=\"#0000ff\"/>".repeat(30);
    let shapes = SQUARE.replace(" fill=\"#0000ff\"", "").repeat(40_000);
    let body = format!(
        "<linearGradient id=\"g\">{stops}</linearGradient><g fill=\"url(#g)\">{shapes}</g>"
    );
    assert_eq!(shown(&svg("shared.svg", &body)), (BLUE, 0));
}
