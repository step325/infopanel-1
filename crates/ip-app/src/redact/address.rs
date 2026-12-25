//! One address: its user and password, its query and its fragment; and whether a text
//! with no scheme is one.

use super::words::words_of;
use super::{HIDDEN, SEPARATORS};

/// The endings of the files a profile shows: `name@2x.png` is one, not an address.
const MEDIA: [&str; 11] = [
    "png", "jpg", "jpeg", "gif", "bmp", "webp", "svg", "ico", "mp4", "webm", "mkv",
];

/// Punctuation that may stand after an address.
pub(super) fn around(c: char) -> bool {
    c.is_whitespace() || SEPARATORS.contains(&c) || matches!(c, ':' | '.' | '?')
}

/// The first word of a text, the space after it left out.
fn first_word(text: &str) -> &str {
    &text[..text.find(char::is_whitespace).unwrap_or(text.len())]
}

/// Whether `word` opens with a drive of Windows.
fn is_drive(word: &str) -> bool {
    matches!(word.as_bytes(), [letter, b':', b'\\' | b'/', ..] if letter.is_ascii_alphabetic())
}

/// Whether `word`, the text up to a first space, opens with `user:`: what follows the
/// space may then be the rest of a password, and its `@` is looked for further on.
pub(super) fn opens_a_password(word: &str) -> bool {
    let apart = !is_drive(word) && !word.starts_with('[') && !word.contains(['/', '?', '#']);
    apart && word.contains(':')
}

/// Whether every `@` of `address` is of its path, as in `cam/@scope/pkg`: each follows a
/// `/`, and the host before the first holds no password.
fn in_path(address: &str) -> bool {
    let host = &address[..address.find(['/', '?', '#']).unwrap_or(address.len())];
    let after_slash = |(at, _): (usize, &str)| address[..at].ends_with('/');
    !host.contains([':', '@']) && address.match_indices('@').all(after_slash)
}

/// Whether the first `/`, `?` or `#` of `address` may be of a password with spaces: a
/// `:` comes before it, outside of an IPv6 address, and an `@` after it on the same line.
fn cut_by_a_space(address: &str) -> bool {
    let line = address.lines().next().unwrap_or_default();
    let end = first_word(line).find(['/', '?', '#']);
    let (authority, after) = line.split_at(end.unwrap_or(first_word(line).len()));
    let bracketed = authority.strip_prefix('[').and_then(|a| a.split_once(']'));
    let outside = bracketed.map_or(authority, |(_, after)| after);
    outside.contains(':') && after.contains('@')
}

/// `address`, what follows the mark of its scheme and possibly more text. All up to the
/// last `@` is user and password, spaces included when `address` is `whole` or opens with
/// `user:`; else only those of its first word are, and a first line that may hold a
/// password cut by a space is all hidden. With `/`, `?` or `#` among them there
/// is no telling where the address is, and nothing is written.
pub(super) fn one(address: &str, whole: bool) -> String {
    let first = first_word(address);
    if !whole && !opens_a_password(first) && cut_by_a_space(address) {
        // An `@` of this line may end a password: nothing of the line is written.
        let end = address.find(['\n', '\r']).unwrap_or(address.len());
        return format!("{HIDDEN}{}", words_of(&address[end..]));
    }
    let span = match whole || opens_a_password(first) {
        true => address,
        false => first,
    };
    let Some(at) = span.rfind('@').filter(|_| !in_path(span)) else {
        return tail(address, whole);
    };
    let (hidden, rest) = (&address[..at], &address[at + 1..]);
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

/// A drive, a path from the root or one with the separators of Windows. Not what opens
/// with `user:password@`, as the user of a domain does, `DOMAIN\name:password@host`.
fn is_path(word: &str) -> bool {
    if is_drive(word) || word.starts_with(['/', '\\']) {
        return true;
    }
    let user = word.split_once('@').map(|(user, _)| user);
    let password = user.is_some_and(|user| user.contains(':'));
    !password && word.contains('\\')
}

fn is_media(word: &str) -> bool {
    let ending = word.rsplit_once('.').map(|(_, ending)| ending);
    ending.is_some_and(|ending| MEDIA.iter().any(|one| one.eq_ignore_ascii_case(ending)))
}

/// A picture or a video two folders deep or more, the first named with an `@`, as
/// `me@home/pics/a.png`: a file, not an address.
fn is_file_in_folders(word: &str) -> bool {
    is_media(word) && !word.contains([':', '?', '#']) && word.matches('/').count() >= 2
}

/// `host:port/...#key`, which no file is named like.
fn is_keyed(word: &str) -> bool {
    let Some((host, rest)) = word.split_once('/') else {
        return false;
    };
    let port = host.rsplit_once(':').map(|(_, port)| port);
    let number = |port: &str| !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit());
    let fragment = rest.split_once('#').map(|(_, fragment)| fragment);
    port.is_some_and(number) && fragment.is_some_and(|fragment| !fragment.is_empty())
}

/// Whether what has no user holds a query or a fragment to hide: a query that names a
/// value, or follows what reads as an address.
fn has_secret_tail(word: &str) -> bool {
    let query = word.split_once('?');
    let asked = query.is_some_and(|(before, query)| {
        query.contains('=') || !query.is_empty() && before.contains(['/', '.'])
    });
    asked || is_keyed(word)
}

/// Whether a text with no scheme is an address with something to hide: a user before an
/// `@`, a query or a fragment. A name with an `@` in a later folder, or one of a picture,
/// is a path.
pub(super) fn is_address(word: &str) -> bool {
    if let Some(rest) = word.strip_prefix("//") {
        return rest.contains(['@', '?']);
    }
    if is_path(word) {
        return false;
    }
    let Some((user, _)) = word.split_once('@') else {
        return has_secret_tail(word);
    };
    let name = !word.contains(['/', ':']) && is_media(word);
    user.contains(':') || !user.contains('/') && !name && !is_file_in_folders(word)
}
