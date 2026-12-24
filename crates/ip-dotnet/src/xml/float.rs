use std::fmt::LowerExp;
use std::str::FromStr;

use super::trim;
use crate::XmlValueError;

/// Digits after which .NET switches a `double` to the exponent notation.
const DOUBLE_DIGITS: i32 = 17;

/// The same threshold for a `float`.
const FLOAT_DIGITS: i32 = 9;

/// Writes a `double`: the shortest text that reads back equal, `INF`, `-INF` or `NaN`.
pub fn write_f64(value: f64) -> String {
    special(value).unwrap_or_else(|| layout(&shortest(value), DOUBLE_DIGITS))
}

/// Writes a `float`, with the digits that identify it among floats.
pub fn write_f32(value: f32) -> String {
    special(f64::from(value)).unwrap_or_else(|| layout(&shortest(value), FLOAT_DIGITS))
}

/// The shortest round-trip digits in exponent form, chosen as .NET's "R" chooses them:
/// when the value sits halfway between two candidates, .NET takes the even digit and
/// Rust the upper one, so the correctly rounded form wins whenever it reads back equal.
fn shortest<T: Copy + PartialEq + LowerExp + FromStr>(value: T) -> String {
    let text = format!("{value:e}");
    let mantissa = text.split('e').next().unwrap_or(&text);
    let decimals = mantissa
        .bytes()
        .filter(u8::is_ascii_digit)
        .count()
        .saturating_sub(1);
    let nearest = format!("{value:.decimals$e}");
    if nearest.parse::<T>().is_ok_and(|read| read == value) {
        nearest
    } else {
        text
    }
}

fn special(value: f64) -> Option<String> {
    let text = match value {
        v if v.is_nan() => "NaN",
        f64::INFINITY => "INF",
        f64::NEG_INFINITY => "-INF",
        _ => return None,
    };
    Some(text.to_owned())
}

/// Rewrites `-d.ddde-7` the way .NET lays the same digits out.
fn layout(scientific: &str, max_digits: i32) -> String {
    let (sign, unsigned) = match scientific.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", scientific),
    };
    let (mantissa, exponent) = unsigned.split_once('e').unwrap_or((unsigned, "0"));
    let exponent: i32 = exponent.parse().unwrap_or(0);
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    // Position of the decimal point, counted from the first digit.
    let point = exponent + 1;
    if point > max_digits || point < -3 {
        let mark = if exponent < 0 { '-' } else { '+' };
        let magnitude = exponent.unsigned_abs();
        return format!("{sign}{mantissa}E{mark}{magnitude:02}");
    }
    let Ok(before) = usize::try_from(point) else {
        let zeros = "0".repeat(point.unsigned_abs() as usize);
        return format!("{sign}0.{zeros}{digits}");
    };
    if before == 0 {
        format!("{sign}0.{digits}")
    } else if before >= digits.len() {
        format!("{sign}{digits}{}", "0".repeat(before - digits.len()))
    } else {
        let (integer, decimals) = digits.split_at(before);
        format!("{sign}{integer}.{decimals}")
    }
}

/// Reads a `double` with the tolerance `XmlSerializer` has: `INF`, `-INF`, `NaN` and
/// `Infinity` in any case, an exponent, no thousands separators. Too large a number reads
/// as infinity.
///
/// These are the rules of the XML files only. They are stricter than
/// `double.TryParse(text, NumberStyles.Any, ...)`, which also takes thousands separators,
/// parentheses, a trailing sign or a currency symbol.
pub fn parse_f64(text: &str) -> Result<f64, XmlValueError> {
    parse(text).ok_or_else(|| XmlValueError::new("double", text))
}

/// Reads a `float`, rounding the decimal text once.
pub fn parse_f32(text: &str) -> Result<f32, XmlValueError> {
    parse(text).ok_or_else(|| XmlValueError::new("float", text))
}

fn parse<T: FromStr + From<f32>>(text: &str) -> Option<T> {
    let body = trim(text);
    match body {
        "INF" => return Some(f32::INFINITY.into()),
        "-INF" => return Some(f32::NEG_INFINITY.into()),
        _ => {}
    }
    // .NET trims any Unicode white space around these names, but not around digits.
    match body.trim().to_ascii_lowercase().as_str() {
        "nan" | "+nan" | "-nan" => Some(f32::NAN.into()),
        "infinity" | "+infinity" => Some(f32::INFINITY.into()),
        "-infinity" => Some(f32::NEG_INFINITY.into()),
        // Rust also takes "inf", so letters other than the exponent are refused first.
        _ if body.bytes().all(|b| b"0123456789+-.eE".contains(&b)) => body.parse().ok(),
        _ => None,
    }
}
