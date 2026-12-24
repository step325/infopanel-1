//! Decimal digits of a finite, non negative double, rounded the way .NET rounds them.

use super::MAX_PRECISION;
use crate::{Culture, NumberFormat};

/// Decimals after which every finite double has only zeros.
const EXACT_DECIMALS: usize = 1074;

/// Significant digits .NET keeps before applying a custom pattern.
const PATTERN_PRECISION: usize = 15;

/// Returns the integer and the decimal digits that `format` shows for `value`.
pub(super) fn split(value: f64, format: &NumberFormat, culture: &Culture) -> (String, String) {
    match *format {
        NumberFormat::Fixed(precision) | NumberFormat::Number(precision) => {
            let precision = precision.unwrap_or(culture.decimal_digits);
            fixed(value, precision.min(MAX_PRECISION) as usize)
        }
        NumberFormat::Pattern {
            integer_digits,
            min_decimals,
            max_decimals,
        } => {
            let (digits, point) = rounded(value, max_decimals as usize);
            let (mut integer, mut decimals) = place(&digits, point);
            let kept = decimals.trim_end_matches('0').len();
            decimals.truncate(kept);
            while decimals.len() < min_decimals as usize {
                decimals.push('0');
            }
            while integer.len() < integer_digits as usize {
                integer.insert(0, '0');
            }
            (integer, decimals)
        }
    }
}

/// The digits of `value` with `precision` decimals. The formatter of the standard library
/// refuses precisions above 65535, so it is asked for the exact digits only.
fn fixed(value: f64, precision: usize) -> (String, String) {
    let exact = precision.min(EXACT_DECIMALS);
    // Rust rounds the exact binary value, ties to even, like .NET's Dragon4.
    let text = format!("{value:.exact$}");
    let Some((integer, decimals)) = text.split_once('.') else {
        return (text, String::new());
    };
    let mut decimals = decimals.to_owned();
    decimals.extend(std::iter::repeat_n('0', precision - exact));
    (integer.to_owned(), decimals)
}

/// Significant digits of `value` cut after `decimals` places, halves going up, and the
/// position of the decimal point counted from the first digit.
fn rounded(value: f64, decimals: usize) -> (Vec<u8>, i64) {
    let precision = PATTERN_PRECISION - 1;
    let text = format!("{value:.precision$e}");
    let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
    let mut digits: Vec<u8> = mantissa.bytes().filter(u8::is_ascii_digit).collect();
    let mut point = exponent.parse::<i64>().unwrap_or(0) + 1;
    let Ok(keep) = usize::try_from(point + decimals as i64) else {
        return (Vec::new(), 0);
    };
    if keep < digits.len() {
        let up = digits[keep] >= b'5';
        digits.truncate(keep);
        if up && increment(&mut digits) {
            point += 1;
        }
    }
    (digits, point)
}

/// Adds one to a string of digits; true when it grew by a leading digit.
fn increment(digits: &mut Vec<u8>) -> bool {
    for digit in digits.iter_mut().rev() {
        if *digit < b'9' {
            *digit += 1;
            return false;
        }
        *digit = b'0';
    }
    digits.insert(0, b'1');
    true
}

/// Splits digits at the decimal point, filling the gaps with zeros.
fn place(digits: &[u8], point: i64) -> (String, String) {
    let before = usize::try_from(point).unwrap_or(0);
    let integer = (0..before)
        .map(|i| char::from(digits.get(i).copied().unwrap_or(b'0')))
        .collect();
    let leading = usize::try_from(-point).unwrap_or(0);
    let decimals = std::iter::repeat_n('0', leading)
        .chain(digits.iter().skip(before).map(|&d| char::from(d)))
        .collect();
    (integer, decimals)
}

/// Inserts `separator` between the groups of `digits`, sizes counted from the right.
pub(super) fn group(digits: &str, sizes: &[u8], separator: &str) -> String {
    let mut groups = Vec::new();
    let mut rest = digits;
    let mut sizes = sizes.iter().map(|&size| usize::from(size));
    let mut size = 0;
    loop {
        size = sizes.next().unwrap_or(size);
        if size == 0 || rest.len() <= size {
            break;
        }
        let (head, tail) = rest.split_at(rest.len() - size);
        groups.push(tail);
        rest = head;
    }
    groups.push(rest);
    groups.reverse();
    groups.join(separator)
}
