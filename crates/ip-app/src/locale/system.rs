//! The locale of the user read from the system field by field, with the choices made in
//! its settings, as .NET does for the culture of the user. Deduced, not observed.

use std::borrow::Cow;

use ip_dotnet::{Calendar, Culture, DateTimeCulture};
use ip_eval::Locale;

use super::{plain, preset};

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
    DateSeparator,
    TimeSeparator,
    ShortDate,
    LongDate,
    ShortTime,
    LongTime,
    MonthDay,
    YearMonth,
    Calendar,
}

type Chosen<'a> = dyn Fn(Field) -> Option<String> + 'a;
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

fn numbers(culture: &mut Culture, chosen: &Chosen<'_>) {
    set(&mut culture.decimal_separator, chosen(Field::Decimal));
    set(&mut culture.group_separator, chosen(Field::Group));
    set(&mut culture.negative_sign, chosen(Field::Negative));
    if let Some(sizes) = chosen(Field::Grouping) {
        culture.group_sizes = Cow::Owned(group_sizes(&sizes));
    }
    if let Some(digits) = chosen(Field::Digits).and_then(|text| text.parse().ok()) {
        culture.decimal_digits = digits;
    }
}

fn names(culture: &mut DateTimeCulture, chosen: &Chosen<'_>) {
    // .NET counts the days from Sunday.
    let day = |number: u32| (number + 6) % 7;
    set_all(&mut culture.day_names, |n| chosen(Field::Day(day(n))));
    set_all(&mut culture.abbreviated_day_names, |n| {
        chosen(Field::ShortDay(day(n)))
    });
    set_all(&mut culture.month_names, |n| chosen(Field::Month(n)));
    set_all(&mut culture.month_genitive_names, |n| {
        chosen(Field::GenitiveMonth(n))
    });
    set_all(&mut culture.abbreviated_month_names, |n| {
        chosen(Field::ShortMonth(n))
    });
    set_all(&mut culture.abbreviated_month_genitive_names, |n| {
        chosen(Field::ShortGenitiveMonth(n))
    });
}

fn patterns(culture: &mut DateTimeCulture, chosen: &Chosen<'_>) {
    set(&mut culture.am_designator, chosen(Field::Am));
    set(&mut culture.pm_designator, chosen(Field::Pm));
    set(&mut culture.date_separator, chosen(Field::DateSeparator));
    set(&mut culture.time_separator, chosen(Field::TimeSeparator));
    set(&mut culture.short_date_pattern, chosen(Field::ShortDate));
    set(&mut culture.long_date_pattern, chosen(Field::LongDate));
    set(&mut culture.short_time_pattern, chosen(Field::ShortTime));
    set(&mut culture.long_time_pattern, chosen(Field::LongTime));
    set(&mut culture.month_day_pattern, chosen(Field::MonthDay));
    set(&mut culture.year_month_pattern, chosen(Field::YearMonth));
    let (date, time) = (&culture.long_date_pattern, &culture.long_time_pattern);
    culture.full_date_time_pattern = Cow::Owned(format!("{date} {time}"));
    // `CAL_THAI`, `CAL_PERSIAN` and `CAL_UMALQURA`.
    culture.calendar = match chosen(Field::Calendar).as_deref() {
        Some("7") => Calendar::ThaiBuddhist,
        Some("22") => Calendar::Persian,
        Some("23") => Calendar::UmAlQura,
        Some(_) => Calendar::Gregorian,
        None => culture.calendar,
    };
}

/// The locale of the language the system calls `name`. `read` gives a field, with or
/// without the choices of the user. A language held as .NET reports it keeps that, but
/// for what the user changed; another is what the system says.
pub(crate) fn locale(name: &str, read: &dyn Fn(Field, bool) -> Option<String>) -> Locale {
    let name = plain(name);
    let held = preset(&name);
    let covered = held.is_some();
    let (mut number, mut date) = held.unwrap_or((Culture::EN_US, DateTimeCulture::EN_US));
    let chosen = |field: Field| {
        let value = read(field, true)?;
        (!covered || read(field, false).as_ref() != Some(&value)).then_some(value)
    };
    numbers(&mut number, &chosen);
    names(&mut date, &chosen);
    patterns(&mut date, &chosen);
    Locale {
        name: Cow::Owned(name),
        numbers: number,
        dates: date,
    }
}

#[cfg(test)]
mod tests {
    use ip_eval::Locale;

    use super::{Field, group_sizes, locale};

    /// Values as Windows would give them for `es-ES`: deduced, not observed.
    fn spanish(field: Field) -> Option<String> {
        Some(match field {
            Field::Decimal => ",".to_owned(),
            Field::Day(day) => format!("día {day}"),
            Field::Grouping => "3;0".to_owned(),
            Field::Digits => "3".to_owned(),
            Field::ShortDate => "d/M/yyyy".to_owned(),
            Field::LongDate => "dddd, d 'de' MMMM".to_owned(),
            Field::LongTime => "H:mm:ss".to_owned(),
            _ => return None,
        })
    }

    #[test]
    fn a_language_that_is_not_held_is_what_the_system_says_from_sunday() {
        let found = locale("es-ES", &|field, _| spanish(field));
        assert_eq!(found.name, "es-ES");
        assert_eq!(found.numbers.decimal_separator, ",");
        assert_eq!(*found.numbers.group_sizes, [3]);
        assert_eq!(found.dates.day_names[0], "día 6");
        assert_eq!(found.dates.day_names[1], "día 0");
        assert_eq!(found.dates.short_date_pattern, "d/M/yyyy");
        let full = "dddd, d 'de' MMMM H:mm:ss";
        assert_eq!(found.dates.full_date_time_pattern, full);
        // What the system does not say stays as in en-US.
        assert_eq!(found.dates.month_names, Locale::EN_US.dates.month_names);
    }

    #[test]
    fn a_held_language_takes_from_the_system_only_what_the_user_changed() {
        let found = locale("it-IT", &|field, changed| match field {
            Field::ShortDate if changed => Some("d-M-yy".to_owned()),
            Field::ShortDate => Some("dd/MM/yyyy".to_owned()),
            Field::Am => Some(String::new()),
            _ => spanish(field),
        });
        assert_eq!(found.dates.short_date_pattern, "d-M-yy");
        assert_eq!(found.dates.am_designator, "AM");
        assert_eq!(found.dates.day_names, Locale::IT_IT.dates.day_names);
        assert_eq!(found.numbers, Locale::IT_IT.numbers);
    }

    #[test]
    fn the_groups_of_windows_become_those_of_dotnet() {
        assert_eq!(group_sizes("3;0"), [3]);
        assert_eq!(group_sizes("3;2;0"), [3, 2]);
        assert_eq!(group_sizes("3"), [3, 0]);
        assert_eq!(group_sizes("0"), [0]);
    }
}
