//! The locale of the user read from the system field by field, as .NET 8 does for the
//! culture of the user: numbers, AM and PM, date and time patterns and the calendar come
//! from Windows whether the user changed them or not; .NET takes from ICU the names of
//! days and months, and the patterns of a month with a day or a year, and here they are
//! those of the system for a language that is not held. Observed under Wine with
//! `tools/oracle/user-locale-windows`, not on Windows.

use std::borrow::Cow;

use ip_dotnet::{Culture, DateTimeCulture};
use ip_eval::Locale;

use self::pattern::{reescape, separator};
use super::{plain, preset};

mod calendar;
mod pattern;
#[cfg(test)]
mod tests;

/// A part of a locale, as Windows names them. Days are counted from Monday and months
/// from January, both from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Field {
    Decimal,
    Group,
    Grouping,
    Negative,
    Digits,
    Day(u32),
    ShortDay(u32),
    Month(u32),
    GenitiveMonth(u32),
    ShortMonth(u32),
    ShortGenitiveMonth(u32),
    Am,
    Pm,
    ShortDate,
    LongDate,
    ShortTime,
    LongTime,
    MonthDay,
    YearMonth,
    Calendar,
    /// A name in the calendar of that number.
    Of(u32, Named),
}

/// What is named differently from a calendar to another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Named {
    Month(u32),
    GenitiveMonth(u32),
    ShortMonth(u32),
    ShortGenitiveMonth(u32),
    Era,
}

/// The locale read from the system.
pub(crate) struct FromSystem {
    pub(crate) locale: Locale,
    /// The calendar of the user, when it is not reproduced or the system has no names
    /// for it, and dates are written in the Gregorian one.
    pub(crate) calendar_given_up: Option<u32>,
}

type Read<'a> = dyn Fn(Field) -> Option<String> + 'a;
type Text = Cow<'static, str>;

fn set(slot: &mut Text, value: Option<String>) {
    if let Some(value) = value {
        *slot = Cow::Owned(value);
    }
}

fn set_all<const N: usize>(slots: &mut [Text; N], value: impl Fn(u32) -> Option<String>) {
    for (number, slot) in (0..).zip(slots) {
        set(slot, value(number));
    }
}

/// `3;2;0` is a group of 3 and then groups of 2; without the closing 0 the last group
/// is not repeated. A leading 0 is no grouping at all.
fn group_sizes(text: &str) -> Vec<u8> {
    let mut sizes: Vec<u8> = text.split(';').filter_map(|n| n.parse().ok()).collect();
    if sizes.first().is_none_or(|&first| first == 0) {
        return vec![0];
    }
    match sizes.pop() {
        Some(0) => {}
        last => sizes.extend(last.into_iter().chain([0])),
    }
    sizes
}

fn set_numbers(culture: &mut Culture, read: &Read<'_>) {
    set(&mut culture.decimal_separator, read(Field::Decimal));
    set(&mut culture.group_separator, read(Field::Group));
    set(&mut culture.negative_sign, read(Field::Negative));
    if let Some(sizes) = read(Field::Grouping) {
        culture.group_sizes = Cow::Owned(group_sizes(&sizes));
    }
    if let Some(digits) = read(Field::Digits).and_then(|text| text.parse().ok()) {
        culture.decimal_digits = digits;
    }
}

fn names(culture: &mut DateTimeCulture, read: &Read<'_>) {
    // .NET counts the days from Sunday.
    let day = |number: u32| (number + 6) % 7;
    set_all(&mut culture.day_names, |n| read(Field::Day(day(n))));
    set_all(&mut culture.abbreviated_day_names, |n| {
        read(Field::ShortDay(day(n)))
    });
    set_all(&mut culture.month_names, |n| read(Field::Month(n)));
    set_all(&mut culture.month_genitive_names, |n| {
        read(Field::GenitiveMonth(n))
    });
    set_all(&mut culture.abbreviated_month_names, |n| {
        read(Field::ShortMonth(n))
    });
    set_all(&mut culture.abbreviated_month_genitive_names, |n| {
        read(Field::ShortGenitiveMonth(n))
    });
    set(&mut culture.month_day_pattern, read(Field::MonthDay));
    set(&mut culture.year_month_pattern, read(Field::YearMonth));
}

fn patterns(culture: &mut DateTimeCulture, read: &Read<'_>) {
    set(&mut culture.am_designator, read(Field::Am));
    set(&mut culture.pm_designator, read(Field::Pm));
    // The separators are those of the patterns, not those Windows names apart.
    if let Some(short) = read(Field::ShortDate).map(|text| reescape(&text)) {
        culture.date_separator = Cow::Owned(separator(&short, "dyM"));
        culture.short_date_pattern = Cow::Owned(short);
    }
    let long_date = read(Field::LongDate).map(|text| reescape(&text));
    set(&mut culture.long_date_pattern, long_date);
    set(&mut culture.short_time_pattern, read(Field::ShortTime));
    if let Some(long) = read(Field::LongTime) {
        culture.time_separator = Cow::Owned(separator(&reescape(&long), "Hhms"));
        culture.long_time_pattern = Cow::Owned(long);
    }
    let (date, time) = (&culture.long_date_pattern, &culture.long_time_pattern);
    culture.full_date_time_pattern = Cow::Owned(format!("{date} {time}"));
}

/// The locale of the language the system calls `name`. `read` gives a field as the user
/// has it. A language held as .NET reports it keeps its names; another takes them from
/// the system too.
pub(crate) fn locale(name: &str, read: &Read<'_>) -> FromSystem {
    let name = plain(name);
    let held = preset(&name);
    let covered = held.is_some();
    let (mut numbers, mut dates) = held.unwrap_or((Culture::EN_US, DateTimeCulture::EN_US));
    set_numbers(&mut numbers, read);
    if !covered {
        names(&mut dates, read);
    }
    patterns(&mut dates, read);
    let calendar_given_up = calendar::set_calendar(&mut dates, covered, read);
    // .NET does not read it from the pattern of French Canada.
    if name == "fr-CA" {
        dates.time_separator = Cow::Borrowed(":");
    }
    let locale = Locale {
        name: Cow::Owned(name),
        numbers,
        dates,
    };
    FromSystem {
        locale,
        calendar_given_up,
    }
}
