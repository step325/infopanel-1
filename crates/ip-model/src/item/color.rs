/// Whether the setter of `LayerColor` takes a text: it adds `#` when missing, then
/// calls `SKColor.Parse` of SkiaSharp.
pub(crate) fn is_color(text: &str) -> bool {
    // SkiaSharp trims the whole text, which starts with `#`, so only its end; then
    // drops every leading `#`.
    let digits = text.trim_end().trim_start_matches('#');
    let hex = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_hexdigit());
    match digits.len() {
        3 | 4 => hex(digits),
        // These are read as one number, which .NET lets start with white space.
        6 | 8 => hex(digits.trim_start_matches([' ', '\t', '\n', '\u{b}', '\u{c}', '\r'])),
        _ => false,
    }
}
