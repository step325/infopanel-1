//! The booleans of a document, for the tests that flip them one at a time.
// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(clippy::panic)]

/// The names of the elements holding a boolean, in the order of the document.
pub fn booleans(text: &str) -> Vec<&str> {
    let lines = text.lines().map(str::trim);
    lines
        .filter(|line| line.contains(">true</") || line.contains(">false</"))
        .filter_map(|line| line.strip_prefix('<')?.split('>').next())
        .collect()
}

/// `text` with the other boolean in the `nth` element called `name`, and nothing else
/// changed.
pub fn flipped(text: &str, name: &str, nth: usize) -> String {
    let open = format!("<{name}>");
    let found = text.match_indices(&open).nth(nth);
    let (at, _) = found.unwrap_or_else(|| panic!("no {name} number {nth}"));
    let (head, tail) = text.split_at(at + open.len());
    let other = match tail.strip_prefix("true<") {
        Some(rest) => format!("false<{rest}"),
        None => match tail.strip_prefix("false<") {
            Some(rest) => format!("true<{rest}"),
            None => panic!("{name} holds no boolean"),
        },
    };
    format!("{head}{other}")
}
