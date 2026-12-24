//! What XmlSerializer accepts and rejects when reading simple types (observed).

// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(clippy::panic)]

mod common;

use ip_dotnet::xml::{Guid, parse_bool, parse_f32, parse_f64};
use ip_dotnet::xml::{parse_i32, parse_i64, parse_u8, parse_u32};

/// Reads `input` as `kind` and shows the result the way the oracle does.
fn read(kind: &str, input: &str, expected: &str) -> Option<bool> {
    let number = |value: String| value == expected;
    match kind {
        "double" => parse_f64(input)
            .ok()
            .map(|v| common::same(v, common::double(expected_or_zero(expected)))),
        "float" => parse_f32(input).ok().map(|v| {
            let want = common::float(expected_or_zero(expected));
            v.to_bits() == want.to_bits() || (v.is_nan() && want.is_nan())
        }),
        "bool" => parse_bool(input).ok().map(|v| number(v.to_string())),
        "int" => parse_i32(input).ok().map(|v| number(v.to_string())),
        "uint" => parse_u32(input).ok().map(|v| number(v.to_string())),
        "long" => parse_i64(input).ok().map(|v| number(v.to_string())),
        "byte" => parse_u8(input).ok().map(|v| number(v.to_string())),
        "guid" => input.parse::<Guid>().ok().map(|v| number(v.to_string())),
        other => panic!("unknown type {other}"),
    }
}

fn expected_or_zero(expected: &str) -> &str {
    if expected.is_empty() { "0" } else { expected }
}

#[test]
fn reading_matches_the_oracle() {
    let mut wrong = Vec::new();
    for row in common::rows("xml_read.tsv") {
        let (kind, input, accepted, value) = (&row[0], &row[1], row[2] == "ok", &row[3]);
        let ok = match read(kind, input, value) {
            Some(matches) => accepted && matches,
            None => !accepted,
        };
        if !ok {
            wrong.push(format!("{kind} {input:?}: oracle {} {value}", row[2]));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} differ: {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(30)]
    );
}

#[test]
fn errors_name_the_rejected_text() {
    let message = parse_i32("ten").unwrap_err().to_string();
    assert!(message.contains("\"ten\""), "{message}");
}

#[test]
fn guid_keeps_the_bytes_in_text_order() {
    let guid: Guid = "00010203-0405-0607-0809-0a0b0c0d0e0f".parse().unwrap();
    let bytes: [u8; 16] = std::array::from_fn(|i| i as u8);
    assert_eq!(guid.as_bytes(), &bytes);
    assert_eq!(Guid::from_bytes(bytes), guid);
}
