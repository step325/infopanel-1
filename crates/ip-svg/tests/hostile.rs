//! Files built to end the program: each costs its own picture and nothing else.

#![allow(clippy::unwrap_used, clippy::print_stdout)]

mod common;

use std::time::{Duration, Instant};

use common::{SQUARE, assert_reads_again, read};
use ip_svg::Plain;

/// Reads a hostile body in time and leaves the reader working.
fn survived(name: &str, body: &str) -> Result<Plain, String> {
    let started = Instant::now();
    let answer = read(body);
    let taken = started.elapsed();
    let outcome = answer.as_ref().map(|plain| plain.document.len());
    println!("{name}: {outcome:?} in {taken:?}");
    assert!(taken < Duration::from_secs(12), "{name}: {taken:?}");
    assert_reads_again();
    answer
}

/// Three masks, each inside the one before.
fn round_masks() -> String {
    let masks: String = (0..3)
        .map(|i| {
            let next = (i + 1) % 3;
            format!(
                "<mask id=\"c{i}\"><rect width=\"20\" height=\"20\" mask=\"url(#c{next})\"/></mask>"
            )
        })
        .collect();
    masks + "<rect width=\"20\" height=\"20\" mask=\"url(#c0)\"/>"
}

#[test]
fn a_circle_of_masks_with_a_double_identifier_is_refused() {
    let body = round_masks() + "<foo id=\"c1\"/>";
    assert!(survived("a", &body).is_err());
}

#[test]
fn double_identifiers_under_use_end_nothing() {
    let body = "<defs><g id=\"a\"/><g id=\"a\"><use xlink:href=\"#b\"/></g>\
                <g id=\"b\"><g><use xlink:href=\"#c\"/></g></g>\
                <g id=\"c\"><use xlink:href=\"#a\"/></g></defs><use xlink:href=\"#b\"/>";
    let _ = survived("b", body);
}

fn base64(bytes: &[u8]) -> String {
    const SET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::new();
    for chunk in bytes.chunks(3) {
        let mut three = [0; 3];
        three[..chunk.len()].copy_from_slice(chunk);
        let bits = u32::from_be_bytes([0, three[0], three[1], three[2]]);
        for i in 0..4 {
            let shown = i <= chunk.len();
            let index = (bits >> (18 - 6 * i)) & 63;
            text.push(if shown {
                char::from(SET[index as usize])
            } else {
                '='
            });
        }
    }
    text
}

/// An SVG inside an SVG is not read at all, whatever its address says it is.
#[test]
fn a_nested_svg_is_left_out() {
    let inner = common::document(&round_masks());
    for mime in ["image/svg+xml", "text/plain", ""] {
        let image = format!(
            "<image width=\"20\" height=\"20\" xlink:href=\"data:{mime};base64,{}\"/>{SQUARE}",
            base64(inner.as_bytes())
        );
        let plain = survived("c", &image).unwrap();
        assert!(
            !plain.document.contains("<image"),
            "{mime}: {}",
            plain.document
        );
    }
}

/// The raster pictures a document carries are still shown.
#[test]
fn a_raster_picture_inside_an_svg_is_kept() {
    let png = "iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAIAAAD91JpzAAAAFklEQVR4nGP4z8AARAwMDP//MzAwAAAf7gP9y5pJpwAAAABJRU5ErkJggg==";
    for mime in ["image/png", "text/plain", ""] {
        let image =
            format!("<image width=\"20\" height=\"20\" xlink:href=\"data:{mime};base64,{png}\"/>");
        let plain = read(&image).unwrap();
        assert!(
            plain.document.contains("<image"),
            "{mime}: {}",
            plain.document
        );
    }
}

#[test]
fn patterns_that_go_round_through_a_link_in_a_text_end_nothing() {
    let patterns: String = (0..3)
        .map(|i| {
            let next = (i + 1) % 3;
            format!(
                "<pattern id=\"c{i}\" width=\"1\" height=\"1\">\
                 <text y=\"1\"><a fill=\"url(#c{next})\">x</a></text></pattern>"
            )
        })
        .collect();
    let body = patterns + "<rect width=\"20\" height=\"20\" fill=\"url(#c0)\"/>";
    let _ = survived("d", &body);
}

/// Peak resident memory of this process, in KiB.
#[cfg(target_os = "linux")]
fn peak() -> u64 {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let line = status
        .lines()
        .find(|line| line.starts_with("VmHWM:"))
        .unwrap();
    line.split_whitespace().nth(1).unwrap().parse().unwrap()
}

#[test]
fn a_marker_repeated_on_every_vertex_costs_the_helper_not_the_program() {
    let marker = "<path d=\"M0 0L1 1L0 1Z\"/>".repeat(300);
    let vertices: String = (1..8000)
        .map(|i| format!("L{} {}", i % 20, i % 19))
        .collect();
    let body = format!(
        "<marker id=\"m\" markerWidth=\"2\" markerHeight=\"2\">{marker}</marker>\
         <path d=\"M0 0{vertices}\" stroke=\"#000\" marker-mid=\"url(#m)\"/>"
    );
    #[cfg(target_os = "linux")]
    let before = peak();
    assert!(survived("e", &body).is_err());
    #[cfg(target_os = "linux")]
    {
        let grown = peak() - before;
        println!("e: this process grew by {grown} KiB");
        assert!(grown < 200 * 1024, "{grown} KiB");
    }
}
