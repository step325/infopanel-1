//! Colors as the profile files write them.

use skia_safe::Color;

use crate::RenderError;

fn hex(part: &str) -> Option<u32> {
    let digits = !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_hexdigit());
    digits.then(|| u32::from_str_radix(part, 16).ok()).flatten()
}

/// `SKColor.TryParse` of SkiaSharp: `RGB`, `ARGB`, `RRGGBB` or `AARRGGBB`, with or
/// without leading `#`. The result is `0xAARRGGBB`; `None` for what it refuses.
pub fn parse_color(text: &str) -> Option<u32> {
    let text = text.trim().trim_start_matches('#');
    if !text.is_ascii() {
        return None;
    }
    match text.len() {
        length @ (3 | 4) => {
            let nibble = |at: usize| hex(text.get(at..=at)?).map(|value| value * 17);
            let alpha = if length == 4 { nibble(0)? } else { 255 };
            let red = nibble(length - 3)?;
            let green = nibble(length - 2)?;
            let blue = nibble(length - 1)?;
            Some(alpha << 24 | red << 16 | green << 8 | blue)
        }
        // These are read as one number, which .NET lets start and end with white space.
        6 => hex(text.trim()).map(|value| 0xff00_0000 | value),
        8 => hex(text.trim()),
        _ => None,
    }
}

/// `SKColor.Parse`, which throws where this fails.
pub(crate) fn color(text: &str) -> Result<Color, RenderError> {
    parse_color(text)
        .map(Color::new)
        .ok_or_else(|| RenderError::Color(text.to_owned()))
}
