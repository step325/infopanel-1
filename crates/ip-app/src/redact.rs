//! What of an address may be written: the log, and what `--render-once` prints, are what
//! a user sends to get help. Paths of files stay whole.

use ip_render::ImageLoadError;

const HIDDEN: &str = "***";

/// What ends an address in running text; a password may hold any of them too.
const SEPARATORS: [char; 10] = [',', ';', '"', '\'', '(', ')', '[', ']', '{', '}'];

/// `message` with no user, password, query or fragment in the addresses it holds.
pub(crate) fn words(message: &str) -> String {
    let words = message.split_inclusive(char::is_whitespace);
    words.map(addresses).collect()
}

/// The line that tells a picture that was not loaded, with no user, password, query or
/// fragment of an address, in the address itself or in what went wrong with it.
pub(crate) fn picture_not_loaded(error: &ImageLoadError) -> String {
    let source = address(&error.source);
    let reason = error.reason.replace(&error.source, &source);
    format!("picture not loaded: {source}: {}", words(&reason))
}

/// `text` with every `scheme://` address in it redacted. Where there is no telling where
/// one ends, nothing is written from it on.
fn addresses(text: &str) -> String {
    let mut written = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once("://") {
        written.push_str(before);
        written.push_str("://");
        let Some(end) = end_of(after) else {
            written.push_str(HIDDEN);
            return written;
        };
        let (body, next) = after.split_at(end);
        written.push_str(&bare(body));
        rest = next;
    }
    written.push_str(rest);
    written
}

/// Where the address `after` starts with ends: at the end, or after the separator that
/// stands before the next scheme.
fn end_of(after: &str) -> Option<usize> {
    let Some(at) = after.find("://") else {
        return Some(after.len());
    };
    let scheme = |c: char| c.is_ascii_alphanumeric() || "+.-".contains(c);
    let before = after[..at].trim_end_matches(scheme);
    before.ends_with(SEPARATORS).then_some(before.len())
}

/// What follows `://`, redacted; the punctuation around it stays.
fn bare(body: &str) -> String {
    let around = |c: char| c.is_whitespace() || SEPARATORS.contains(&c) || c == ':' || c == '.';
    let (address, punctuation) = body.split_at(body.trim_end_matches(around).len());
    format!("{}{punctuation}", after_scheme(address))
}

/// Whether what has no `scheme://` is the path of a file rather than an address written
/// without its scheme: no path of Windows holds a `?`.
fn is_file(source: &str) -> bool {
    let drive = source.get(1..3).is_some_and(|s| s == ":\\" || s == ":/");
    let user = source.split_once('@').is_some_and(|(u, _)| u.contains(':'));
    drive || source.starts_with(['/', '\\']) || !(user || source.contains('?'))
}

fn address(source: &str) -> String {
    match source.contains("://") {
        true => addresses(source),
        false if is_file(source) => source.to_owned(),
        false => after_scheme(source),
    }
}

/// Whether what reads as a port is none: a password cut by a space or a line.
fn cut(authority: &str) -> bool {
    let named = !authority.contains('@') && !authority.starts_with('[');
    let port = authority.split_once(':').map(|(_, port)| port);
    named && port.is_some_and(|port| !port.bytes().all(|b| b.is_ascii_digit()))
}

/// `user:password@host/path?query#fragment` as `host/path?***`.
fn after_scheme(rest: &str) -> String {
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (authority, tail) = rest.split_at(end);
    // A password with `/`, `?` or `#` that was not escaped runs past what reads as the
    // host: with an `@` further on there is no telling where it ends.
    let user = authority.contains('@') || authority.contains(':') && !authority.ends_with(']');
    if user && tail.contains('@') || cut(authority) {
        return HIDDEN.to_owned();
    }
    let host = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    match tail.find(['?', '#']) {
        Some(at) => format!("{host}{}{HIDDEN}", &tail[..=at]),
        None => format!("{host}{tail}"),
    }
}

#[cfg(test)]
mod tests;
