//! ToUpper() and ToLower() with a culture against .NET 8 with ICU (observed).

// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::HashMap;

use ip_dotnet::{to_lower, to_upper};

/// The cultures of the table that differ from the invariant one somewhere.
const CULTURES: [&str; 9] = [
    "",
    "tr-TR",
    "az-Latn-AZ",
    "az-Cyrl-AZ",
    "en-US",
    "it-IT",
    "el-GR",
    "ka-GE",
    // The locale of `LANG=C`, which .NET treats as the invariant culture.
    "C",
];

fn character(code: &str) -> char {
    char::from_u32(u32::from_str_radix(code, 16).unwrap()).unwrap()
}

/// Upper and lower case of every character that changes, under one culture.
fn expected(rows: &[Vec<String>], culture: &str) -> HashMap<char, (char, char)> {
    let of = |name: &'static str| rows.iter().filter(move |r| r[0] == name);
    let own = rows
        .iter()
        .filter(|r| r[0] == culture && !culture.is_empty());
    of("")
        .chain(own)
        .map(|r| (character(&r[1]), (character(&r[2]), character(&r[3]))))
        .collect()
}

#[test]
fn every_character_matches_the_oracle() {
    let rows = common::rows("casing_map.tsv");
    let all: String = (0..=u32::from(char::MAX))
        .filter_map(char::from_u32)
        .collect();
    for culture in CULTURES {
        let table = expected(&rows, culture);
        let (upper, lower) = (to_upper(&all, culture), to_lower(&all, culture));
        assert_eq!(upper.chars().count(), all.chars().count(), "{culture:?}");
        assert_eq!(lower.chars().count(), all.chars().count(), "{culture:?}");
        let wrong: Vec<String> = all
            .chars()
            .zip(upper.chars().zip(lower.chars()))
            .filter(|&(c, ours)| ours != *table.get(&c).unwrap_or(&(c, c)))
            .map(|(c, ours)| format!("{c:?}: ours {ours:?}, .NET {:?}", table.get(&c)))
            .take(20)
            .collect();
        assert!(wrong.is_empty(), "{culture:?}: {wrong:#?}");
    }
}

#[test]
fn texts_match_the_oracle() {
    for row in common::rows("casing_text.tsv") {
        let (culture, text) = (&row[0], &row[1]);
        assert_eq!(to_upper(text, culture), row[2], "{culture:?} {text:?}");
        assert_eq!(to_lower(text, culture), row[3], "{culture:?} {text:?}");
    }
}

/// Deduced: the name of a system locale may come in other shapes than the .NET ones.
#[test]
fn turkic_languages_are_told_by_their_subtag() {
    for name in ["tr", "TR-tr", "az_AZ", "tr-CY"] {
        assert_eq!(to_upper("i", name), "\u{130}", "{name:?}");
    }
    for name in ["trv-TW", "en-TR"] {
        assert_eq!(to_upper("i", name), "I", "{name:?}");
    }
}

/// Deduced: .NET refuses a name with an encoding, which only a system locale carries.
#[test]
fn the_encoding_of_a_system_locale_is_ignored() {
    for name in ["C.UTF-8", "c.utf8"] {
        assert_eq!(to_upper("\u{131}", name), "\u{131}", "{name:?}");
        assert_eq!(to_lower("\u{130}", name), "\u{130}", "{name:?}");
    }
    assert_eq!(to_upper("i", "tr.UTF-8"), "\u{130}");
}
