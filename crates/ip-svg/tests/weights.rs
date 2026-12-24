//! What Skia works through for one element is not one: the primitives of its filters, the
//! segments of its paths and the bytes of its pictures.

#![allow(clippy::unwrap_used, clippy::print_stdout)]

mod common;

use std::time::{Duration, Instant};

use common::{SQUARE, assert_reads_again, base64, read};

const BOX: &str = "x=\"0\" y=\"0\" width=\"20\" height=\"20\"";

fn refused(name: &str, body: &str, expected: &str) {
    let started = Instant::now();
    let reason = read(body).map(|plain| plain.document.len()).unwrap_err();
    let taken = started.elapsed();
    println!("{name}: {reason} in {taken:?}");
    assert!(reason.contains(expected), "{name}: {reason}");
    assert!(taken < Duration::from_secs(1), "{name}: {taken:?}");
}

/// A square through a filter of `primitives`.
fn filtered(primitives: &str) -> String {
    let square = SQUARE.replace("/>", " filter=\"url(#f)\"/>");
    format!("<filter id=\"f\">{primitives}</filter>{square}")
}

/// `links` primitives, each made of the one before by `link`.
fn chain(links: usize, link: impl Fn(&str) -> String) -> String {
    let mut all = "<feOffset result=\"r0\"/>".to_owned();
    for i in 1..links {
        let primitive = link(&format!("r{}", i - 1));
        all += &primitive.replacen(' ', &format!(" result=\"r{i}\" "), 1);
    }
    all
}

#[test]
fn a_long_chain_of_primitives_is_nested_too_deeply() {
    let offsets = chain(1000, |before| format!("<feOffset in=\"{before}\"/>"));
    refused("chain", &filtered(&offsets), "nested too deeply");
    // Without `in` a primitive takes the one before.
    let unnamed = "<feOffset dx=\"1\"/>".repeat(1000);
    refused("unnamed", &filtered(&unnamed), "nested too deeply");
    assert_reads_again();
}

#[test]
fn primitives_that_fan_out_draw_too_much() {
    let composite = chain(26, |b| format!("<feComposite in=\"{b}\" in2=\"{b}\"/>"));
    refused("composite", &filtered(&composite), "draws too much");
    let merge = chain(26, |b| {
        format!("<feMerge ><feMergeNode in=\"{b}\"/><feMergeNode in=\"{b}\"/></feMerge>")
    });
    refused("merge", &filtered(&merge), "draws too much");
    assert_reads_again();
}

#[test]
fn a_filter_shared_by_many_multiplies_its_cost() {
    let floods = "<feFlood/>".repeat(1000);
    let users = SQUARE.replace("/>", " filter=\"url(#f)\"/>").repeat(1100);
    // Only a filter in user units is shared: any other is copied for each user.
    let shared = format!("<filter id=\"f\" filterUnits=\"userSpaceOnUse\" {BOX}>");
    let body = format!("{shared}{floods}</filter>{users}");
    refused("floods", &body, "draws too much");
    // What a primitive holds counts too.
    let many = "<rect width=\"1\" height=\"1\"/>".repeat(2000);
    let users = SQUARE.replace("/>", " filter=\"url(#f)\"/>").repeat(600);
    let body = format!(
        "<defs><g id=\"g\">{many}</g></defs>{shared}<feImage xlink:href=\"#g\"/></filter>{users}"
    );
    refused("image", &body, "draws too much");
    assert_reads_again();
}

#[test]
fn ordinary_filters_are_read() {
    let shadow = "<feGaussianBlur in=\"SourceAlpha\" stdDeviation=\"2\"/><feOffset dx=\"2\" result=\"o\"/>\
                  <feFlood flood-color=\"#000\"/><feComposite in2=\"o\" operator=\"in\"/>\
                  <feMerge><feMergeNode/><feMergeNode in=\"SourceGraphic\"/></feMerge>";
    let drop = "<feDropShadow dx=\"2\" dy=\"2\" stdDeviation=\"1\"/>";
    for primitives in [shadow, drop] {
        let plain = read(&filtered(primitives)).unwrap();
        assert!(plain.document.contains("<filter"), "{}", plain.document);
    }
}

/// A path of `segments` segments.
fn path(segments: usize) -> String {
    let lines: String = (1..segments)
        .map(|i| format!("L{} {}", i % 20, i % 19))
        .collect();
    format!("<path d=\"M0 0{lines}\" fill=\"#ffffff\"/>")
}

#[test]
fn a_long_path_counts_for_its_length_at_every_use() {
    let used = SQUARE.replace("/>", " mask=\"url(#m)\"/>");
    let mask = format!(
        "<mask id=\"m\" maskUnits=\"userSpaceOnUse\" {BOX}>{}</mask>",
        path(100_000)
    );
    refused(
        "path",
        &format!("{mask}{}", used.repeat(1000)),
        "draws too much",
    );
    assert!(read(&format!("{mask}{used}")).is_ok());
    assert!(read(&path(100_000)).is_ok());
}

/// A PNG as far as `usvg` looks at it, of `length` bytes.
fn picture(length: usize) -> String {
    let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR\0\0\0\x02\0\0\0\x02\x08\x02\0\0\0".to_vec();
    bytes.resize(length, 0);
    format!(
        "<image id=\"i\" width=\"20\" height=\"20\" xlink:href=\"data:image/png;base64,{}\"/>",
        base64(&bytes)
    )
}

#[test]
fn a_large_picture_counts_for_its_bytes_at_every_use() {
    let image = picture(200 * 1024);
    let used = SQUARE.replace("/>", " mask=\"url(#m)\"/>");
    let mask = format!("<mask id=\"m\" maskUnits=\"userSpaceOnUse\" {BOX}>{image}</mask>");
    assert!(read(&format!("{mask}{used}")).is_ok());
    refused(
        "shared",
        &format!("{mask}{}", used.repeat(30_000)),
        "draws too much",
    );
    // Written out at each use, it does not even get to the check.
    let uses = "<use xlink:href=\"#i\"/>".repeat(30_000);
    assert!(read(&format!("<defs>{image}</defs>{uses}")).is_err());
    assert_reads_again();
}
