//! Reads the tables printed by `tools/oracle/numbers` (every value in them is observed).
//!
//! `IP_DOTNET_FIXTURES` points the tests at another directory, to compare against a
//! much larger run of the oracle than the one committed in `tests/data`.

// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(clippy::unwrap_used)]

use std::path::PathBuf;

/// Returns the rows of one table, with the fields unescaped.
pub fn rows(name: &str) -> Vec<Vec<String>> {
    let directory = std::env::var_os("IP_DOTNET_FIXTURES")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data"));
    let text = std::fs::read_to_string(directory.join(name)).unwrap();
    let rows: Vec<Vec<String>> = text
        .split_terminator('\n')
        .map(|line| line.split('\t').map(unescape).collect())
        .collect();
    assert!(!rows.is_empty(), "{name} is empty");
    rows
}

/// Turns sixteen hexadecimal digits back into a double.
#[allow(dead_code)]
pub fn double(bits: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(bits, 16).unwrap())
}

/// Turns eight hexadecimal digits back into a float.
#[allow(dead_code)]
pub fn float(bits: &str) -> f32 {
    f32::from_bits(u32::from_str_radix(bits, 16).unwrap())
}

/// Bit equality, except that any NaN equals any NaN.
#[allow(dead_code)]
pub fn same(left: f64, right: f64) -> bool {
    left.to_bits() == right.to_bits() || (left.is_nan() && right.is_nan())
}

fn unescape(field: &str) -> String {
    let mut out = String::new();
    let mut chars = field.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('t') => out.push('\t'),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some(other) => out.push(other),
            None => out.push('\\'),
        }
    }
    out
}
