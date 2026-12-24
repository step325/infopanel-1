//! The value of a property, as far as whether the original reads it goes.

use std::collections::HashSet;

/// The value at the start of `css`: up to the end of the declaration, which a `;` inside
/// parentheses, as in `url(&quot;#a&quot;)`, is not.
pub(super) fn declared(css: &str) -> &str {
    let mut open = 0_u32;
    let end = css.find(|c| {
        match c {
            '(' => open += 1,
            ')' => open = open.saturating_sub(1),
            _ => {}
        }
        open == 0 && (c == ';' || c == '}')
    });
    &css[..end.unwrap_or(css.len())]
}

/// Each declaration of `name` in `css`: where the name and where its value are written,
/// and the value.
pub(super) fn written<'a>(
    css: &'a str,
    name: &'a str,
) -> impl Iterator<Item = (usize, usize, &'a str)> {
    css.match_indices(name).filter_map(move |(at, _)| {
        // The whole name: not the end of a longer one, nor a part of a selector.
        let before = css[..at].chars().next_back();
        let whole = before.is_none_or(|c| c.is_whitespace() || ";{".contains(c))
            || css[..at].ends_with("*/");
        let after = css[at + name.len()..].trim_start().strip_prefix(':')?;
        whole.then(|| (at, css.len() - after.len(), declared(after)))
    })
}

/// The one word a value says, without comments and `!important`, in small letters.
pub(super) fn word(value: &str) -> String {
    let mut left = value;
    let mut said = String::new();
    while let Some((before, comment)) = left.split_once("/*") {
        said.push_str(before);
        left = comment.split_once("*/").map_or("", |(_, after)| after);
    }
    said.push_str(left);
    plain(&said).to_ascii_lowercase()
}

fn plain(value: &str) -> &str {
    let value = value.trim();
    let value = value.strip_suffix("!important").unwrap_or(value);
    value.trim_end()
}

pub(super) fn is_percent(value: &str) -> bool {
    plain(value).ends_with('%')
}

/// Whether every function in the value is a `url` of one of `filters`.
pub(super) fn names_only(value: &str, filters: &HashSet<&str>) -> bool {
    let value = plain(value);
    if !value.contains('(') {
        return true;
    }
    let named = |part: &str| {
        let inside = part.trim().strip_prefix("url(");
        let inside = inside.map(|inside| {
            let inside = inside.replace("&quot;", "").replace("&apos;", "");
            inside.replace(['"', '\''], "").trim().to_owned()
        });
        let id = inside
            .as_deref()
            .and_then(|inside| inside.strip_prefix('#'));
        id.is_some_and(|id| filters.contains(id))
    };
    value.split_terminator(')').all(named)
}
