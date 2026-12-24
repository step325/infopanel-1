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
