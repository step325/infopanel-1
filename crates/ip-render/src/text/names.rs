//! The guesses on family names of `SkiaGraphics.LoadTypeface`.

use skia_safe::font_style::Width;

/// The words taken out of a name, in this order.
const DESCRIPTORS: [&str; 18] = [
    "Ultra Compressed",
    "Ultra Condensed",
    "Compressed",
    "Condensed",
    "Extended",
    "Narrow",
    "Wide",
    "Black",
    "Bold",
    "Semibold",
    "Light",
    "Thin",
    "Heavy",
    "Medium",
    "Regular",
    "Italic",
    "Oblique",
    "BT",
];

/// The first place where `word`, which is ASCII, stands in `text`, whatever its case.
fn find(text: &str, word: &str) -> Option<usize> {
    let windows = text.as_bytes().windows(word.len());
    windows
        .enumerate()
        .find(|(_, window)| window.eq_ignore_ascii_case(word.as_bytes()))
        .map(|(at, _)| at)
}

/// `Regex.Replace(text, @"\s*word\s*", " ", IgnoreCase)`: also inside other words.
fn blank(text: &str, word: &str) -> String {
    let (mut done, mut rest) = (String::new(), text);
    while let Some(at) = find(rest, word) {
        done.push_str(rest[..at].trim_end());
        done.push(' ');
        rest = rest[at + word.len()..].trim_start();
    }
    done.push_str(rest);
    done
}

/// `ExtractBaseFamilyName`: the name without the words that describe a style.
pub fn extract_base_family_name(name: &str) -> String {
    let stripped = DESCRIPTORS
        .iter()
        .fold(name.to_owned(), |text, word| blank(&text, word));
    stripped.trim().to_owned()
}

/// The width the C# asks for, from the words of the name.
pub(super) fn width_from_name(name: &str) -> Width {
    let has = |word| find(name, word).is_some();
    if has("Ultra Compressed") || has("Ultra Condensed") {
        Width::ULTRA_CONDENSED
    } else if has("Compressed") || has("Condensed") {
        Width::CONDENSED
    } else {
        Width::NORMAL
    }
}

/// Whether the system gave what was asked rather than its fallback: one name holds the
/// other, and it is not `Segoe UI`, the fallback of Windows.
pub(super) fn is_requested(asked: &str, got: &str) -> bool {
    let (asked, got) = (asked.to_uppercase(), got.to_uppercase());
    got != "SEGOE UI" && (asked.contains(&got) || got.contains(&asked))
}

#[cfg(test)]
mod tests {
    use super::{is_requested, width_from_name};
    use skia_safe::font_style::Width;

    #[test]
    fn a_fallback_is_not_what_was_asked_deduced() {
        assert!(is_requested("Arial Narrow", "arial"));
        assert!(!is_requested("Arial", "Liberation Sans"));
        assert!(!is_requested("Segoe UI", "Segoe UI"));
    }

    #[test]
    fn the_width_comes_from_the_words_of_the_name_deduced() {
        assert_eq!(width_from_name("X ultra condensed"), Width::ULTRA_CONDENSED);
        assert_eq!(width_from_name("X Compressed"), Width::CONDENSED);
        assert_eq!(width_from_name("X Narrow"), Width::NORMAL);
    }
}
