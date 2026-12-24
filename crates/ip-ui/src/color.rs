//! Colors as the profile and settings files write them: `#AARRGGBB` text.

/// Red, green, blue and alpha of a text in one of the forms `SKColor.TryParse` reads:
/// `RGB`, `ARGB`, `RRGGBB` or `AARRGGBB`, with or without `#`. The renderer has its own
/// copy of the rule, which this crate cannot depend on.
pub(crate) fn parse(text: &str) -> Option<[u8; 4]> {
    let digits = text.trim().trim_start_matches('#');
    if !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let pair = |at: usize| u8::from_str_radix(digits.get(at..at + 2)?, 16).ok();
    let single = |at: usize| {
        let value = u8::from_str_radix(digits.get(at..=at)?, 16).ok()?;
        Some(value * 17)
    };
    Some(match digits.len() {
        3 => [single(0)?, single(1)?, single(2)?, 255],
        4 => [single(1)?, single(2)?, single(3)?, single(0)?],
        6 => [pair(0)?, pair(2)?, pair(4)?, 255],
        8 => [pair(2)?, pair(4)?, pair(6)?, pair(0)?],
        _ => return None,
    })
}

/// The text WPF gives a color: `#AARRGGBB` in capitals.
pub(crate) fn format([red, green, blue, alpha]: [u8; 4]) -> String {
    format!("#{alpha:02X}{red:02X}{green:02X}{blue:02X}")
}

/// What to store for a text the user typed: only a whole color, with six or eight
/// digits, so that an unfinished one is not taken.
pub(crate) fn typed(text: &str) -> Option<String> {
    let digits = text.trim().trim_start_matches('#').len();
    parse(text)
        .filter(|_| digits == 6 || digits == 8)
        .map(format)
}

#[cfg(test)]
mod tests {
    use super::{format, parse, typed};

    #[test]
    fn the_four_forms_are_read() {
        assert_eq!(parse("#FF102030"), Some([16, 32, 48, 255]));
        assert_eq!(parse("102030"), Some([16, 32, 48, 255]));
        assert_eq!(parse("#8123"), Some([17, 34, 51, 136]));
        assert_eq!(parse("123"), Some([17, 34, 51, 255]));
        for wrong in ["", "#", "red", "#12345", "#éé", "+12345"] {
            assert_eq!(parse(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn written_as_wpf_writes_them() {
        assert_eq!(format([16, 32, 48, 128]), "#80102030");
        assert_eq!(typed("abcdef").as_deref(), Some("#FFABCDEF"));
        assert_eq!(typed("#fff"), None);
    }
}
