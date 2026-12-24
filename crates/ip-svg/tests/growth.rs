//! References that grow without end: `usvg` writes a mask twice for every mask that
//! holds it, so the time doubles at each level.

#![allow(clippy::unwrap_used, clippy::print_stdout)]

mod common;

use std::time::{Duration, Instant};

use common::{SQUARE, assert_reads_again, read};

/// A square seen through `levels` masks, each used inside the next `uses` times.
fn masked(levels: usize, uses: usize, by_style: bool) -> String {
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
    body + &used(levels - 1).replace("#ffffff", "#0000ff")
}

#[test]
fn references_that_grow_without_end_cost_only_their_picture() {
    let bodies = [
        ("chain28", masked(28, 1, false)),
        ("chain900", masked(900, 1, false)),
        ("styled28", masked(28, 1, true)),
        ("fanned40", masked(40, 2, false)),
    ];
    for (name, body) in bodies {
        let started = Instant::now();
        let answer = read(&body).map(|plain| plain.document.len());
        let taken = started.elapsed();
        println!("{name}: {answer:?} in {taken:?}");
        assert!(answer.is_err(), "{name}");
        assert!(taken < Duration::from_secs(12), "{name}: {taken:?}");
    }
    assert!(read(&masked(6, 1, false)).is_ok());
    assert_reads_again();
}

/// A big drawing whose shapes all take one paint is not mistaken for one that grows.
#[test]
fn many_shapes_that_share_a_gradient_are_read() {
    let stops = "<stop stop-color=\"#0000ff\"/>".repeat(30);
    let shapes = SQUARE.replace(" fill=\"#0000ff\"", "").repeat(40_000);
    let body = format!(
        "<linearGradient id=\"g\">{stops}</linearGradient><g fill=\"url(#g)\">{shapes}</g>"
    );
    assert!(read(&body).is_ok());
}
