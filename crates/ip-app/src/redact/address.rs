//! One address: its user and password, its query and its fragment; and the words of a
//! text that are an address with no scheme.

use super::{HIDDEN, SEPARATORS};

/// The endings of the files a profile shows: `name@2x.png` is one, not an address.
const MEDIA: [&str; 11] = [
    "png", "jpg", "jpeg", "gif", "bmp", "webp", "svg", "ico", "mp4", "webm", "mkv",
];

/// Punctuation that may stand after an address.
fn around(c: char) -> bool {
    c.is_whitespace() || SEPARATORS.contains(&c) || matches!(c, ':' | '.' | '?')
}

/// `address`, what follows the mark of its scheme and possibly more text. All up to the
/// last `@` is user and password, spaces included; with `/`, `?` or `#` among it there is
/// no telling where the address is, and nothing is written.
pub(super) fn one(address: &str, whole: bool) -> String {
    let Some((hidden, rest)) = address.rsplit_once('@') else {
        return tail(address, whole);
    };
    if hidden.contains(['/', '?', '#']) {
        return HIDDEN.to_owned();
    }
    let told = match hidden.contains(char::is_whitespace) {
        true => "***@",
        false => "",
    };
    format!("{told}{}", tail(rest, whole))
}

/// The address at the start of `rest`, which has no user left, then what follows it.
fn tail(rest: &str, whole: bool) -> String {
    let end = match whole {
        true => rest.len(),
        false => rest.find(char::is_whitespace).unwrap_or(rest.len()),
    };
    let (address, following) = rest.split_at(end);
    let (address, punctuation) = address.split_at(address.trim_end_matches(around).len());
    let following = words_of(following);
    format!("{}{punctuation}{following}", bare(address))
}

/// Whether what reads as a port is none: a password cut before its `@`.
fn cut(authority: &str) -> bool {
    let port = authority.split_once(':').map(|(_, port)| port);
    let number = |port: &str| port.bytes().all(|b| b.is_ascii_digit());
    !authority.starts_with('[') && port.is_some_and(|port| !number(port))
}

/// `host/path?query#fragment` as `host/path?***`.
fn bare(address: &str) -> String {
    let end = address.find(['/', '?', '#']).unwrap_or(address.len());
    if cut(&address[..end]) {
        return HIDDEN.to_owned();
    }
    match address.find(['?', '#']) {
        Some(at) => format!("{}{HIDDEN}", &address[..=at]),
        None => address.to_owned(),
    }
}

/// A drive, a path from the root or one with the separators of Windows.
fn is_path(word: &str) -> bool {
    let drive = word.get(1..3).is_some_and(|s| s == ":\\" || s == ":/");
    drive || word.starts_with('/') || word.contains('\\')
}

fn is_media(word: &str) -> bool {
    let ending = word.rsplit_once('.').map(|(_, ending)| ending);
    ending.is_some_and(|ending| MEDIA.iter().any(|one| one.eq_ignore_ascii_case(ending)))
}

/// Whether a text with no scheme is an address with something to hide: a user before an
/// `@`, or a query. A name with an `@` in a later folder, or one of a picture, is a path.
pub(super) fn is_address(word: &str) -> bool {
    if let Some(rest) = word.strip_prefix("//") {
        return rest.contains(['@', '?']);
    }
    if is_path(word) {
        return false;
    }
    let Some((user, _)) = word.split_once('@') else {
        let query = word.split_once('?').map(|(_, query)| query);
        return query.is_some_and(|query| query.contains('='));
    };
    let name = !word.contains(['/', ':']) && is_media(word);
    user.contains(':') || !user.contains('/') && !name
}

/// One word, the space after it included.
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

/// A text with no scheme, each address in it redacted.
pub(super) fn words_of(text: &str) -> String {
    text.split_inclusive(char::is_whitespace)
        .map(word)
        .collect()
}
