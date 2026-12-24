//! Reading of the oracle vectors (`tools/oracle/beada`).

#![allow(clippy::unwrap_used, reason = "helpers of the tests")]
#![allow(dead_code, reason = "each test file uses its own part")]

/// The lines of a vector file, split on spaces.
pub fn vectors(text: &str) -> Vec<Vec<&str>> {
    text.lines().map(|line| line.split(' ').collect()).collect()
}

/// Bytes of a hex field, `-` being none.
pub fn unhex(field: &str) -> Vec<u8> {
    if field == "-" {
        return Vec::new();
    }
    let pairs = (0..field.len()).step_by(2);
    pairs
        .map(|at| u8::from_str_radix(&field[at..at + 2], 16).unwrap())
        .collect()
}

/// Text of a hex field.
pub fn text(field: &str) -> String {
    String::from_utf8(unhex(field)).unwrap()
}

pub fn hex(data: &[u8]) -> String {
    data.iter().map(|byte| format!("{byte:02x}")).collect()
}
