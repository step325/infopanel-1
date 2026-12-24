//! `DateTime.ToString(format, culture)` of .NET 8.

mod calendar;
mod culture;
mod names;
mod pattern;
mod persian;
mod render;
mod standard;
mod um_al_qura;
mod value;

pub use calendar::Calendar;
pub use culture::DateTimeCulture;
pub use value::{DateTimeValue, DayOfWeek};

use crate::DateFormatError;

/// Writes `value` as `value.ToString(format, culture)` does in .NET 8 for a local
/// `DateTime`, such as `DateTime.Now`.
///
/// An empty format means `G`. A format one UTF-16 unit long names a standard pattern
/// of the culture; anything longer is a custom pattern.
///
/// # Errors
///
/// Returns an error exactly where .NET throws `FormatException`.
pub fn format_date_time(
    value: &DateTimeValue,
    format: &str,
    culture: &DateTimeCulture,
) -> Result<String, DateFormatError> {
    let resolved = standard::resolve(format, culture)?;
    let tokens = pattern::parse(&resolved.pattern)?;
    // .NET writes the universal time of `U` in the Gregorian calendar.
    let value = if resolved.universal {
        value.to_universal()
    } else {
        resolved.culture.calendar.convert(*value)
    };
    Ok(render::render(&tokens, &value, resolved.culture))
}

/// Whether .NET accepts `format`, that is, would not throw `FormatException`.
///
/// The answer is the same in every culture whose own patterns are well formed.
pub fn is_valid_date_format(format: &str) -> bool {
    standard::resolve(format, &DateTimeCulture::INVARIANT)
        .and_then(|resolved| pattern::parse(&resolved.pattern))
        .is_ok()
}
