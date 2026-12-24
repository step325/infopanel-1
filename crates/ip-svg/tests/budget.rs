//! What the resolved document would cost Skia, which draws it inside the program at every
//! frame: masks, clips and patterns stay shared there, and Skia follows each use.

#![allow(clippy::unwrap_used, clippy::print_stdout)]

mod common;

use std::time::{Duration, Instant};

use common::{assert_reads_again, read};

const RECT: &str = "<rect width=\"20\" height=\"20\" fill=\"#ffffff\"";
/// The same rectangle for every user: `usvg` then keeps one copy of the element.
const SHARED: &str = "x=\"0\" y=\"0\" width=\"20\" height=\"20\"";

/// `links` elements of one kind, each using the one before `uses` times, then one use.
fn chain(kind: &str, links: usize, uses: usize) -> String {
    let (open, attribute) = match kind {
        "mask" => (format!("maskUnits=\"userSpaceOnUse\" {SHARED}"), "mask"),
        "clipPath" => (String::new(), "clip-path"),
        _ => (format!("patternUnits=\"userSpaceOnUse\" {SHARED}"), "fill"),
    };
    let used = |link: usize| {
        let rect = match attribute {
            "fill" => RECT.replace(" fill=\"#ffffff\"", ""),
            _ => RECT.to_owned(),
        };
        format!("{rect} {attribute}=\"url(#e{link})\"/>")
    };
    let mut body = String::new();
    for link in 0..links {
        let inside = match link {
            0 => format!("{RECT}/>"),
            _ => used(link - 1).repeat(uses),
        };
        body += &format!("<{kind} id=\"e{link}\" {open}>{inside}</{kind}>");
    }
    body + &used(links - 1)
}

fn refused(name: &str, body: &str, expected: &str) {
    let started = Instant::now();
    let reason = read(body).map(|plain| plain.document.len()).unwrap_err();
    println!("{name}: {reason} in {:?}", started.elapsed());
    assert!(reason.contains(expected), "{name}: {reason}");
}

/// As deep as `usvg` itself goes through in a moment: its time doubles at each link too,
/// so longer fans never reach the check.
#[test]
fn references_that_fan_out_draw_too_much() {
    for kind in ["clipPath", "pattern"] {
        let started = Instant::now();
        refused(kind, &chain(kind, 19, 2), "draws too much");
        assert!(started.elapsed() < Duration::from_secs(1), "{kind}");
    }
    // `usvg` is exponential on masks inside masks: here the cost is that of one mask of
    // many shapes used many times.
    let shapes = format!("{RECT}/>").repeat(1100);
    let uses = format!("{RECT} mask=\"url(#m)\"/>").repeat(1100);
    let body =
        format!("<mask id=\"m\" maskUnits=\"userSpaceOnUse\" {SHARED}>{shapes}</mask>{uses}");
    let started = Instant::now();
    refused("mask", &body, "draws too much");
    assert!(started.elapsed() < Duration::from_secs(1), "mask");
    assert_reads_again();
}

/// Past what `usvg` gets through in time, whatever refuses them.
#[test]
fn fans_of_forty_links_end_nothing() {
    for kind in ["mask", "clipPath", "pattern"] {
        refused(kind, &chain(kind, 40, 2), "the SVG");
    }
    assert_reads_again();
}

#[test]
fn long_chains_of_references_are_nested_too_deeply() {
    for kind in ["clipPath", "pattern"] {
        refused(kind, &chain(kind, 900, 1), "nested too deeply");
    }
    // The other way to chain them: the element names the one before for itself. A chain
    // of masks made of their content does not get through `usvg`.
    for (kind, attribute) in [("mask", "mask"), ("clipPath", "clip-path")] {
        let mut body = format!("<{kind} id=\"e0\">{RECT}/></{kind}>");
        for link in 1..900 {
            let before = link - 1;
            body += &format!(
                "<{kind} id=\"e{link}\" {attribute}=\"url(#e{before})\">{RECT}/></{kind}>"
            );
        }
        body += &format!("{RECT} {attribute}=\"url(#e899)\"/>");
        refused(&format!("{kind} on itself"), &body, "nested too deeply");
    }
    assert_reads_again();
}

/// Sharing is ordinary: what is used a few dozen times is read.
#[test]
fn a_mask_a_clip_and_a_pattern_used_often_are_read() {
    let mut body = format!(
        "<mask id=\"m\">{RECT}/></mask><clipPath id=\"c\">{RECT}/></clipPath>\
         <pattern id=\"p\" width=\"0.5\" height=\"0.5\">{RECT}/></pattern>"
    );
    body += &"<g mask=\"url(#m)\"><g clip-path=\"url(#c)\">\
              <rect width=\"9\" height=\"9\" fill=\"url(#p)\"/></g></g>"
        .repeat(40);
    let plain = read(&body).unwrap();
    for element in ["<mask", "<clipPath", "<pattern"] {
        assert!(plain.document.contains(element), "{element}");
    }
}
