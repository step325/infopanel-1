use std::borrow::Cow;

use super::DateTimeCulture;
use super::pattern::Token;
use super::value::{DateTimeValue, TICKS_PER_SECOND};

/// Writes the tokens of a pattern for one value.
pub(super) fn render(tokens: &[Token], value: &DateTimeValue, culture: &DateTimeCulture) -> String {
    let mut out = String::new();
    for token in tokens {
        write(&mut out, token, value, culture);
    }
    out
}

fn write(out: &mut String, token: &Token, value: &DateTimeValue, culture: &DateTimeCulture) {
    match *token {
        Token::Literal(c) => out.push(c),
        Token::Hour12(width) => number(out, (u32::from(value.hour) + 11) % 12 + 1, width),
        Token::Hour24(width) => number(out, value.hour.into(), width),
        Token::Minute(width) => number(out, value.minute.into(), width),
        Token::Second(width) => number(out, value.second.into(), width),
        Token::Fraction { digits, trim } => fraction(out, value.ticks, digits, trim),
        Token::Designator { initial_only } => designator(out, value.hour, initial_only, culture),
        Token::Day(width) => number(out, value.day.into(), width),
        Token::DayName { abbreviated } => {
            let names = if abbreviated {
                &culture.abbreviated_day_names
            } else {
                &culture.day_names
            };
            out.push_str(&names[value.day_of_week as usize]);
        }
        Token::Month(width) => number(out, value.month.into(), width),
        Token::MonthName {
            abbreviated,
            genitive,
        } => month_name(out, value.month, abbreviated, genitive, culture),
        // `y` and `yy` keep the last two digits, longer runs pad the whole year.
        Token::Year(width @ (1 | 2)) => number(out, (value.year % 100).into(), width),
        Token::Year(width) => number(out, value.year.into(), width),
        Token::Era => out.push_str(&culture.era_name),
        Token::Offset(length) => offset(out, value.offset_minutes, length),
        Token::RoundTripOffset => offset(out, value.offset_minutes, 3),
        Token::TimeSeparator => out.push_str(&culture.time_separator),
        Token::DateSeparator => out.push_str(&culture.date_separator),
    }
}

/// Appends `value` with zeros in front up to `width` characters. The formatter of the
/// standard library is not used because it refuses widths above 65535.
fn number(out: &mut String, value: u32, width: usize) {
    let digits = value.to_string();
    out.extend(std::iter::repeat_n('0', width.saturating_sub(digits.len())));
    out.push_str(&digits);
}

/// The first `digits` decimals of the second, cut and not rounded.
fn fraction(out: &mut String, ticks: u32, digits: usize, trim: bool) {
    let mut width = digits;
    let dropped = 7_usize.saturating_sub(digits) as u32;
    let mut value = (ticks % TICKS_PER_SECOND) / 10_u32.pow(dropped);
    while trim && width > 0 && value.is_multiple_of(10) {
        value /= 10;
        width -= 1;
    }
    if width > 0 {
        number(out, value, width);
    } else if out.ends_with('.') {
        // `F` with nothing to show also removes the point written before it.
        out.pop();
    }
}

/// `initial_only` takes one whole character, where .NET takes one UTF-16 unit and cuts a
/// character outside the BMP in half.
fn designator(out: &mut String, hour: u8, initial_only: bool, culture: &DateTimeCulture) {
    let text = if hour < 12 {
        &culture.am_designator
    } else {
        &culture.pm_designator
    };
    if initial_only {
        out.extend(text.chars().next());
    } else {
        out.push_str(text);
    }
}

fn month_name(
    out: &mut String,
    month: u8,
    abbreviated: bool,
    genitive: bool,
    culture: &DateTimeCulture,
) {
    let names: &[Cow<'static, str>; 12] = match (abbreviated, genitive) {
        (false, false) => &culture.month_names,
        (false, true) => &culture.month_genitive_names,
        (true, false) => &culture.abbreviated_month_names,
        (true, true) => &culture.abbreviated_month_genitive_names,
    };
    let index = usize::from(month).wrapping_sub(1);
    out.push_str(names.get(index).map_or("", |name| name));
}

fn offset(out: &mut String, minutes: i16, length: usize) {
    out.push(if minutes < 0 { '-' } else { '+' });
    let minutes = u32::from(minutes.unsigned_abs());
    number(out, minutes / 60, length.min(2));
    if length > 2 {
        out.push(':');
        number(out, minutes % 60, 2);
    }
}
