//! `String.ToUpper()` and `String.ToLower()` of .NET 8 with ICU under a culture.
//!
//! .NET maps one character at a time to one character, so the text never grows: `ß` and
//! `ﬁ` stay as they are, where `str::to_uppercase` writes `SS` and `FI`.
//!
//! The `culture` of these functions is a .NET or system name, such as `it-IT` or
//! `tr_TR.UTF-8`; the empty name and `C` are the invariant culture.

/// The three ways cultures treat the letter I.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Casing {
    Invariant,
    Common,
    /// Turkish and Azerbaijani: the dot of `i` stays in upper case.
    Turkic,
}

impl Casing {
    fn of(culture: &str) -> Self {
        // A system locale may end with its encoding, as in `C.UTF-8`.
        let name = culture.split('.').next().unwrap_or(culture);
        let language = name.split(['-', '_']).next().unwrap_or(name);
        if name.is_empty() || name.eq_ignore_ascii_case("C") {
            Self::Invariant
        } else if ["tr", "az"]
            .iter()
            .any(|t| language.eq_ignore_ascii_case(t))
        {
            Self::Turkic
        } else {
            Self::Common
        }
    }

    fn upper(self, c: char) -> char {
        match (self, c) {
            (Self::Turkic, 'i') => '\u{130}',
            (Self::Invariant, '\u{131}') => c,
            // Greek with iota subscript: the whole mapping is two letters, the single
            // one is the capital with the subscript.
            (_, '\u{1f80}'..='\u{1f87}' | '\u{1f90}'..='\u{1f97}' | '\u{1fa0}'..='\u{1fa7}') => {
                char::from_u32(u32::from(c) + 8).unwrap_or(c)
            }
            (_, '\u{1fb3}') => '\u{1fbc}',
            (_, '\u{1fc3}') => '\u{1fcc}',
            (_, '\u{1ff3}') => '\u{1ffc}',
            _ => single(c, c.to_uppercase()),
        }
    }

    fn lower(self, c: char) -> char {
        match (self, c) {
            (Self::Turkic, 'I') => '\u{131}',
            (Self::Invariant, '\u{130}') => c,
            // The only letter whose whole lower case is two characters.
            (_, '\u{130}') => 'i',
            _ => single(c, c.to_lowercase()),
        }
    }
}

/// The mapping when it is one character, else the original one.
fn single(original: char, mut mapped: impl Iterator<Item = char>) -> char {
    match (mapped.next(), mapped.next()) {
        (Some(only), None) => only,
        _ => original,
    }
}

/// Writes `text` as `text.ToUpper()` does when `culture` is the current one.
pub fn to_upper(text: &str, culture: &str) -> String {
    let casing = Casing::of(culture);
    text.chars().map(|c| casing.upper(c)).collect()
}

/// Writes `text` as `text.ToLower()` does when `culture` is the current one.
pub fn to_lower(text: &str, culture: &str) -> String {
    let casing = Casing::of(culture);
    text.chars().map(|c| casing.lower(c)).collect()
}
