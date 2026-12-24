//! What of an address may be written: the log, and what `--render-once` prints, are what
//! a user sends to get help. Better too much hidden than too little. Paths of files stay
//! whole.

mod address;
#[cfg(test)]
mod tests;
mod words;

use ip_render::ImageLoadError;

use address::{is_address, one};
use words::words_of;

const HIDDEN: &str = "***";

/// What ends an address in running text; a password may hold any of them too.
const SEPARATORS: [char; 10] = [',', ';', '"', '\'', '(', ')', '[', ']', '{', '}'];

/// What comes between a scheme and the address, also as written in JSON.
const MARKS: [&str; 2] = ["://", r":\/\/"];

/// `message` with no user, password, query or fragment in the addresses it holds.
pub(crate) fn words(message: &str) -> String {
    redacted(message, false)
}

/// The line that tells a picture that was not loaded, with no user, password, query or
/// fragment of an address, in the address itself or in what went wrong with it.
pub(crate) fn picture_not_loaded(error: &ImageLoadError) -> String {
    let source = source_of(&error.source);
    let reason = error.reason.replace(&error.source, &source);
    format!("picture not loaded: {source}: {}", words(&reason))
}

/// The source of a picture, which is one address or the path of a file, spaces and all.
fn source_of(source: &str) -> String {
    if mark(source).is_some() {
        return redacted(source, true);
    }
    if !is_address(source) {
        return source.to_owned();
    }
    let slashes = if source.starts_with("//") { "//" } else { "" };
    format!("{slashes}{}", one(&source[slashes.len()..], true))
}

/// The first mark of `text`, and where it is.
fn mark(text: &str) -> Option<(usize, &'static str)> {
    let found = MARKS
        .iter()
        .filter_map(|mark| Some((text.find(mark)?, *mark)));
    found.min_by_key(|&(at, _)| at)
}

/// Where the address `after` a mark ends, `next` being where the next mark is: after the
/// separator or the space before its scheme. `None` if there is no telling.
fn end_of(after: &str, next: usize) -> Option<usize> {
    let scheme = |c: char| c.is_ascii_alphanumeric() || "+.-".contains(c);
    let before = after[..next].trim_end_matches(scheme);
    let apart = |c: char| c.is_whitespace() || SEPARATORS.contains(&c);
    before.ends_with(apart).then_some(before.len())
}

/// `text` with every address in it redacted; with `whole`, what follows a mark is all
/// one address, else it ends at the first space.
fn redacted(text: &str, whole: bool) -> String {
    let mut written = String::new();
    let mut rest = text;
    while let Some((at, found)) = mark(rest) {
        let (before, after) = (&rest[..at], &rest[at + found.len()..]);
        written.push_str(&words_of(before));
        written.push_str(found);
        let end = match mark(after) {
            None => Some(after.len()),
            Some((next, _)) => end_of(after, next),
        };
        let Some(end) = end else {
            written.push_str(HIDDEN);
            return written;
        };
        let (body, following) = after.split_at(end);
        written.push_str(&marked(before, body, whole));
        rest = following;
    }
    written.push_str(&words_of(rest));
    written
}

/// What follows the mark after `before`; the path of a `file:` address stays.
fn marked(before: &str, body: &str, whole: bool) -> String {
    let scheme = before.len().checked_sub(4).and_then(|at| before.get(at..));
    if !scheme.is_some_and(|scheme| scheme.eq_ignore_ascii_case("file")) {
        return one(body, whole);
    }
    let end = body.find(char::is_whitespace).unwrap_or(body.len());
    format!("{}{}", &body[..end], words_of(&body[end..]))
}
