//! `Math.Round` and the casts from floating point of .NET 8 on x64.

/// Most decimal digits `Math.Round` accepts.
const MAX_DIGITS: u32 = 15;

/// Above this magnitude `Math.Round` with digits returns the value untouched.
const ROUND_LIMIT: f64 = 1e16;

/// `Math.Round(value)`: the nearest integer, ties to even.
pub fn round_even(value: f64) -> f64 {
    value.round_ties_even()
}

/// `Math.Round(value, 0, MidpointRounding.AwayFromZero)`.
pub fn round_away(value: f64) -> f64 {
    value.round()
}

/// `Math.Round(value, digits)`: scales by a power of ten, rounds ties to even and
/// scales back, exactly as .NET does. `None` above 15 digits, where .NET throws.
pub fn round_digits(value: f64, digits: u32) -> Option<f64> {
    if digits > MAX_DIGITS {
        return None;
    }
    if value.abs() >= ROUND_LIMIT || value.is_nan() {
        return Some(value);
    }
    let power = 10_u64.pow(digits) as f64;
    Some((value * power).round_ties_even() / power)
}

/// `(int)value`: toward zero; NaN and anything out of range give `i32::MIN`.
///
/// Rust's `as` saturates instead, which is what .NET 9 does but not .NET 8 on x64.
pub fn to_i32(value: f64) -> i32 {
    let whole = value.trunc();
    if (f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&whole) {
        whole as i32
    } else {
        i32::MIN
    }
}

/// `(long)value`: toward zero; NaN and anything out of range give `i64::MIN`.
pub fn to_i64(value: f64) -> i64 {
    // 2^63 is the first value too large for a long, and is exact as a double.
    const END: f64 = 9_223_372_036_854_775_808.0;
    let whole = value.trunc();
    if (-END..END).contains(&whole) {
        whole as i64
    } else {
        i64::MIN
    }
}

/// `(byte)value`: the low byte of [`to_i32`], so `-1.9` gives 255 and `256` gives 0.
pub fn to_u8(value: f64) -> u8 {
    to_i32(value).to_le_bytes()[0]
}
