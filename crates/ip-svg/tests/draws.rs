//! What the helper draws: the pixels of the box asked for, stretched as the original
//! stretches them, and what leaves the box of the picture, which the original draws too.

#![allow(clippy::unwrap_used)]

mod common;

use common::{BLUE, CLEAR, GREEN, RED, SQUARE, document, draw, pixel, reader};
use ip_svg::{MAX_SIDE, Request, fit};

const HALVES: &str = "<rect width=\"10\" height=\"20\" fill=\"#ff0000\"/>\
                      <rect x=\"10\" width=\"10\" height=\"20\" fill=\"#00ff00\"/>";

#[test]
fn a_picture_comes_at_its_natural_size() {
    let picture = draw(HALVES).unwrap();
    assert_eq!((picture.natural, picture.size), ((20, 20), (20, 20)));
    assert_eq!(picture.margins, [0; 4]);
    assert_eq!(picture.pixels.len(), 20 * 20 * 4);
    assert_eq!(pixel(&picture, 9, 19), RED);
    assert_eq!(pixel(&picture, 10, 0), GREEN);
}

/// Each side stretches by itself, as in `DrawPicture`.
#[test]
fn a_size_asked_for_stretches_each_side() {
    let bytes = document(HALVES);
    let picture = reader()
        .draw(bytes.as_bytes(), Request::Size(200, 5))
        .unwrap();
    assert_eq!((picture.natural, picture.size), ((20, 20), (200, 5)));
    assert_eq!(picture.pixels.len(), 200 * 5 * 4);
    assert_eq!(pixel(&picture, 99, 4), RED);
    assert_eq!(pixel(&picture, 100, 0), GREEN);
}

/// Drawn at the size asked for, not enlarged: a circle keeps a sharp edge.
#[test]
fn a_large_picture_of_a_small_file_is_sharp() {
    let bytes = document("<circle cx=\"10\" cy=\"10\" r=\"10\" fill=\"#0000ff\"/>");
    let picture = reader()
        .draw(bytes.as_bytes(), Request::Size(400, 400))
        .unwrap();
    // Across the left edge: nothing at one pixel out, all at one pixel in.
    assert_eq!(pixel(&picture, 0, 200), BLUE);
    let row: Vec<u8> = (0..400).map(|x| pixel(&picture, x, 100)[3]).collect();
    let soft = row.iter().filter(|&&a| a > 0 && a < 255).count();
    assert!(soft <= 4, "{soft} pixels of soft edge");
}

/// The original does not cut a picture at its box (observed with `tools/oracle/images`):
/// what leaves it comes back in the margins.
#[test]
fn what_leaves_the_box_comes_in_the_margins() {
    let body = "<rect x=\"-5\" y=\"-2\" width=\"10\" height=\"10\" fill=\"#ff0000\"/>\
                <rect x=\"18\" y=\"18\" width=\"5\" height=\"8\" fill=\"#00ff00\"/>";
    let picture = draw(body).unwrap();
    assert_eq!(picture.margins, [5, 2, 3, 6]);
    assert_eq!((picture.width(), picture.height()), (28, 28));
    assert_eq!(pixel(&picture, -5, -2), RED);
    assert_eq!(pixel(&picture, 22, 25), GREEN);
    assert_eq!(pixel(&picture, 10, 10), CLEAR);
}

/// No further than half a side: the surface is four boxes at most.
#[test]
fn the_margins_are_bounded_by_the_box() {
    let body = "<rect x=\"-1000\" y=\"-1000\" width=\"3000\" height=\"3000\" fill=\"#ff0000\"/>";
    let picture = draw(body).unwrap();
    assert_eq!(picture.margins, [10; 4]);
    let bytes = document(body);
    let asked = Request::Size(MAX_SIDE, 100);
    let picture = reader().draw(bytes.as_bytes(), asked).unwrap();
    assert_eq!(picture.margins, [0, 50, 0, 50]);
}

#[test]
fn a_blank_root_draws_nothing_at_the_size_of_its_view_box() {
    let text = document(SQUARE).replace(
        "width=\"20\" height=\"20\">",
        "width=\"0\" height=\"0\" viewBox=\"0 0 30 20\">",
    );
    let picture = reader().draw(text.as_bytes(), Request::Natural).unwrap();
    assert_eq!((picture.natural, picture.size), ((30, 20), (30, 20)));
    assert!(picture.pixels.iter().all(|&byte| byte == 0));
}

#[test]
fn a_picture_without_a_size_is_empty_at_any_size() {
    let text = document("").replace(" width=\"20\" height=\"20\"", "");
    for request in [Request::Natural, Request::Size(50, 50)] {
        let picture = reader().draw(text.as_bytes(), request).unwrap();
        assert_eq!((picture.natural, picture.size), ((0, 0), (0, 0)));
        assert!(picture.pixels.is_empty());
    }
}

/// A side that is not a number of pixels counts as none.
#[test]
fn a_natural_size_that_is_not_finite_is_empty() {
    let text = document(SQUARE).replace("width=\"20\"", "width=\"3e38in\"");
    let picture = reader().draw(text.as_bytes(), Request::Natural).unwrap();
    assert_eq!(picture.natural.0, 0);
    assert!(picture.pixels.is_empty());
}

#[test]
fn a_size_beyond_the_limits_is_refused() {
    let bytes = document(SQUARE);
    for (width, height) in [(MAX_SIDE + 1, 10), (10, MAX_SIDE + 1), (0, 10), (10, 0)] {
        let asked = Request::Size(width, height);
        let reason = reader().draw(bytes.as_bytes(), asked).unwrap_err();
        assert!(reason.contains("limits"), "{width}x{height}: {reason}");
    }
    let asked = Request::Size(MAX_SIDE, MAX_SIDE);
    assert!(reader().draw(bytes.as_bytes(), asked).is_ok());
}

/// The same function on both sides of the pipe.
#[test]
fn a_natural_size_beyond_the_limits_is_reduced_in_proportion() {
    assert_eq!(fit(8192, 100), (MAX_SIDE, 50));
    assert_eq!(fit(100, i32::MAX), (1, MAX_SIDE));
    assert_eq!(fit(4096, 4096), (4096, 4096));
    assert_eq!(fit(0, 10), (0, 0));
    assert_eq!(fit(10, -1), (0, 0));
    let text = document(SQUARE).replace(
        "width=\"20\" height=\"20\">",
        "width=\"1e9\" height=\"5e8\">",
    );
    let picture = reader().draw(text.as_bytes(), Request::Natural).unwrap();
    assert_eq!(picture.natural, (1_000_000_000, 500_000_000));
    assert_eq!(picture.size, (MAX_SIDE, MAX_SIDE / 2));
}

#[test]
fn a_text_is_drawn() {
    let picture = draw("<text y=\"15\" font-size=\"16\" fill=\"#ffffff\">Ag</text>").unwrap();
    assert!(
        picture
            .pixels
            .as_chunks::<4>()
            .0
            .iter()
            .any(|p| p[3] == 255)
    );
}
