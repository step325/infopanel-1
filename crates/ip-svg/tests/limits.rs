//! The plain limits that protect the SVG parser of Skia inside the program.

#![allow(clippy::unwrap_used)]

mod common;

use common::{SQUARE, assert_reads_again, document, read, reader};

const LARGEST: usize = 16 * 1024 * 1024;

#[test]
fn a_file_over_the_limit_is_refused() {
    let mut bytes = document(SQUARE).into_bytes();
    bytes.resize(LARGEST + 1, b' ');
    let reason = reader().read(&bytes).unwrap_err();
    assert!(reason.contains("too large"), "{reason}");
    assert_reads_again();
}

/// Few references make far more text than the file holds.
#[test]
fn a_resolved_document_over_the_limit_is_refused() {
    let many = "<rect width=\"1\" height=\"1\"/>".repeat(400);
    let uses = "<use xlink:href=\"#a\"/>".repeat(1000);
    let reason = read(&format!("<defs><g id=\"a\">{many}</g></defs>{uses}")).unwrap_err();
    assert!(!reason.is_empty());
    assert_reads_again();
}

#[test]
fn groups_nested_too_deeply_are_refused() {
    let nested = |depth: usize| {
        let open = "<g opacity=\"0.999\">".repeat(depth);
        read(&format!("{open}{SQUARE}{}", "</g>".repeat(depth)))
    };
    assert!(nested(200).is_ok());
    for depth in [300, 1000, 100_000] {
        assert!(nested(depth).is_err(), "{depth}");
    }
    assert_reads_again();
}
