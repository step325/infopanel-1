mod digits;

use std::str::FromStr;

use crate::{Culture, FormatError};

/// Longest precision of `F` and `N`: .NET throws above it.
const MAX_PRECISION: u32 = 999_999_999;

/// Longest custom pattern accepted.
const MAX_PATTERN_LENGTH: usize = 1100;

/// A numeric format string of .NET, limited to the kinds the application uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberFormat {
    /// `F` or `Fn`: fixed decimals; `None` takes the culture's number of digits.
    Fixed(Option<u32>),
    /// `N` or `Nn`: like `F`, with the integer digits grouped.
    Number(Option<u32>),
    /// A pattern such as `0.0` or `0.##`.
    Pattern {
        /// Integer digits always written.
        integer_digits: u32,
        /// Decimal digits always written.
        min_decimals: u32,
        /// Decimal digits written when they are not zero.
        max_decimals: u32,
    },
}

impl FromStr for NumberFormat {
    type Err = FormatError;

    fn from_str(format: &str) -> Result<Self, Self::Err> {
        let unsupported = || FormatError::Unsupported(format.to_owned());
        match format.chars().next() {
            Some('F' | 'f') => precision(&format[1..]).map(Self::Fixed),
            Some('N' | 'n') => precision(&format[1..]).map(Self::Number),
            _ => pattern(format),
        }
        .ok_or_else(unsupported)
    }
}

fn precision(text: &str) -> Option<Option<u32>> {
    if text.is_empty() {
        return Some(None);
    }
    if !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let value: u32 = text.parse().ok()?;
    (value <= MAX_PRECISION).then_some(Some(value))
}

fn pattern(format: &str) -> Option<NumberFormat> {
    let (integer, decimals) = match format.split_once('.') {
        Some((_, "")) => return None,
        Some(parts) => parts,
        None => (format, ""),
    };
    let zeros = !integer.is_empty() && integer.bytes().all(|b| b == b'0');
    let digits = decimals.bytes().all(|b| b == b'0' || b == b'#');
    if !zeros || !digits || format.len() > MAX_PATTERN_LENGTH {
        return None;
    }
    Some(NumberFormat::Pattern {
        integer_digits: u32::try_from(integer.len()).ok()?,
        min_decimals: u32::try_from(decimals.rfind('0').map_or(0, |i| i + 1)).ok()?,
        max_decimals: u32::try_from(decimals.len()).ok()?,
    })
}

/// Writes `value` as `value.ToString(format, culture)` does in .NET 8.
///
/// Halfway cases differ by kind: `F` and `N` round the exact binary value, ties to even
/// (`0.125` gives `0.12`), while patterns first keep 15 significant digits and then
/// round halves away from zero (`0.125` gives `0.13`).
pub fn format_number(value: f64, format: &NumberFormat, culture: &Culture) -> String {
    if value.is_nan() {
        return culture.nan.to_string();
    }
    if value.is_infinite() {
        let symbol = if value > 0.0 {
            &culture.positive_infinity
        } else {
            &culture.negative_infinity
        };
        return symbol.to_string();
    }
    let (mut integer, decimals) = digits::split(value.abs(), format, culture);
    if let NumberFormat::Number(_) = format {
        integer = digits::group(&integer, &culture.group_sizes, &culture.group_separator);
    }
    let mut out = String::new();
    // .NET Core keeps the sign of a value that rounds to zero.
    if value.is_sign_negative() {
        out.push_str(&culture.negative_sign);
    }
    out.push_str(&integer);
    if !decimals.is_empty() {
        out.push_str(&culture.decimal_separator);
        out.push_str(&decimals);
    }
    out
}
