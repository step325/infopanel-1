//! The number in `RawValue`, `RawMin` or `RawMax`.

use serde_json::value::RawValue;

/// `None` for what the helper also sends as no number: null, NaN and the infinities.
///
/// From 0.9.7 it is a JSON number, parsed here once into the `f32` .NET holds. 0.9.5 and
/// 0.9.6 write the text of the format of the sensor instead, in the culture of their PC.
pub(super) fn number(raw: &RawValue) -> Option<f32> {
    let text = raw.get();
    let parsed = if text.starts_with('"') {
        formatted(&serde_json::from_str::<String>(text).ok()?)
    } else {
        text.parse().ok()
    };
    parsed.filter(|value: &f32| value.is_finite())
}

/// The number before the unit, as in `"-12,5 °C"`. A missing one leaves only the unit, and
/// the names .NET gives to NaN and infinity in any culture are not numbers.
pub(super) fn formatted(text: &str) -> Option<f32> {
    let token = text.split(' ').next()?;
    let plain: String = token
        .chars()
        .filter_map(|c| match c {
            // The minus sign of some cultures, and their decimal separators.
            '\u{2212}' => Some('-'),
            ',' | '\u{66b}' => Some('.'),
            // Marks of the direction of writing.
            '\u{200e}' | '\u{200f}' | '\u{61c}' => None,
            other => Some(other),
        })
        .collect();
    plain.parse().ok()
}
