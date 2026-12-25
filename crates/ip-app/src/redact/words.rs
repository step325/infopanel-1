//! The words of a text that are an address with no scheme.

use super::SEPARATORS;
use super::address::{around, is_address, one, opens_a_password};

/// One word, or the words of a password with spaces, the space after them included.
fn word(word: &str) -> String {
    let core = word.trim_start_matches(SEPARATORS);
    let before = &word[..word.len() - core.len()];
    let trimmed = core.trim_end_matches(around);
    if !is_address(trimmed) {
        return word.to_owned();
    }
    let after = &core[trimmed.len()..];
    let slashes = if trimmed.starts_with("//") { "//" } else { "" };
    let hidden = one(&trimmed[slashes.len()..], true);
    format!("{before}{slashes}{hidden}{after}")
}

/// Where the word that holds the byte `at` ends, the space after it included.
fn end_of_word(text: &str, at: usize) -> usize {
    let Some(space) = text[at..].find(char::is_whitespace) else {
        return text.len();
    };
    let after = &text[at + space..];
    text.len() - after.len() + after.chars().next().map_or(0, char::len_utf8)
}

/// Where the piece of `text` that starts it ends: its first word, or, when that reads as
/// `user:` and the start of a password, all up to the word with the `@` that ends it, if
/// that reads as an address.
/// With no scheme to say that an address begins, the name must hold a letter and the
/// password must have started: `12:30` and `error:` are no such thing.
fn piece(text: &str) -> usize {
    let first = end_of_word(text, 0);
    let opening = text[..first].trim_end().trim_start_matches(SEPARATORS);
    let started = opening.split_once(':').is_some_and(|(name, password)| {
        name.chars().any(char::is_alphabetic) && !password.is_empty()
    });
    if !started || opening.contains('@') || !opens_a_password(opening) {
        return first;
    }
    let Some(at) = text.find('@') else {
        return first;
    };
    let end = end_of_word(text, at);
    let joined = text[..end].trim_start_matches(SEPARATORS);
    // What reads as a path would be written whole, with the passwords it holds: then the
    // piece is the first word alone, and each of the others is judged by itself.
    match is_address(joined.trim_end_matches(around)) {
        true => end,
        false => first,
    }
}

/// A text with no scheme, each address in it redacted.
pub(super) fn words_of(text: &str) -> String {
    let mut written = String::new();
    let mut rest = text;
    while !rest.is_empty() {
        let (next, following) = rest.split_at(piece(rest));
        written.push_str(&word(next));
        rest = following;
    }
    written
}
