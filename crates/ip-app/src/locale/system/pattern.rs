//! What .NET does to a date or time pattern of Windows before using it, after
//! `ReescapeWin32String` and `GetSeparator` of `CultureData`.

/// Windows has no `\` escape and writes a quote inside quotes as `''`: .NET doubles the
/// first and turns the second into `\'`.
pub(super) fn reescape(pattern: &str) -> String {
    let mut written = String::with_capacity(pattern.len());
    let mut quoted = false;
    let mut left = pattern.chars().peekable();
    while let Some(next) = left.next() {
        match next {
            '\'' if quoted && left.peek() == Some(&'\'') => {
                left.next();
                written.push_str("\\'");
                continue;
            }
            '\'' => quoted = !quoted,
            '\\' => written.push('\\'),
            _ => {}
        }
        written.push(next);
    }
    written
}

/// Where the first of `parts` outside quotes is, from `from` on.
fn part(pattern: &[char], from: usize, parts: &str) -> Option<usize> {
    let mut quoted = false;
    let mut at = from;
    while let Some(&next) = pattern.get(at) {
        if !quoted && parts.contains(next) {
            return Some(at);
        }
        match next {
            '\\' if matches!(pattern.get(at + 1), Some('\'' | '\\')) => at += 1,
            '\'' => quoted = !quoted,
            _ => {}
        }
        at += 1;
    }
    None
}

/// The text without its quotes and with `\x` as `x`.
fn unescape(text: &[char]) -> String {
    let mut written = String::new();
    let mut left = text.iter();
    while let Some(&next) = left.next() {
        match next {
            '\'' => {}
            '\\' => written.extend(left.next()),
            _ => written.push(next),
        }
    }
    written
}

/// The separator .NET derives from a pattern: what is between the first run of one of
/// `parts` and the next part; empty if there is no next one.
pub(super) fn separator(pattern: &str, parts: &str) -> String {
    let pattern: Vec<char> = pattern.chars().collect();
    let Some(mut at) = part(&pattern, 0, parts) else {
        return String::new();
    };
    let first = pattern[at];
    while pattern.get(at) == Some(&first) {
        at += 1;
    }
    match part(&pattern, at, parts) {
        Some(end) => unescape(&pattern[at..end]),
        None => String::new(),
    }
}

/// Expected texts observed with `tools/oracle/user-locale-windows` under Wine.
#[cfg(test)]
mod tests {
    use super::{reescape, separator};

    #[test]
    fn a_backslash_of_windows_is_doubled() {
        assert_eq!(reescape(r"'on' dd\.MM"), r"'on' dd\\.MM");
        assert_eq!(reescape("dd/MM"), "dd/MM");
    }

    /// Deduced from the source of .NET, not observed.
    #[test]
    fn a_doubled_quote_inside_quotes_becomes_an_escaped_one() {
        assert_eq!(reescape("h 'o''clock'"), r"h 'o\'clock'");
        assert_eq!(reescape("d ''o'' M"), "d ''o'' M");
    }

    #[test]
    fn the_date_separator_is_read_from_the_pattern() {
        let date = |pattern: &str| separator(&reescape(pattern), "dyM");
        assert_eq!(date("d-M-yy"), "-");
        assert_eq!(date("dd'. 'MM'. 'yyyy"), ". ");
        assert_eq!(date(r"'on' dd\.MM"), r"\.");
        assert_eq!(date("yyyy'd'MM"), "d");
    }

    #[test]
    fn the_time_separator_is_read_from_the_pattern() {
        let time = |pattern: &str| separator(&reescape(pattern), "Hhms");
        assert_eq!(time("H.mm.ss"), ".");
        assert_eq!(time("HH' h 'mm"), " h ");
        assert_eq!(time("hh'o''clock' tt"), "");
        assert_eq!(time("HH"), "");
    }
}
