use ip_eval::Locale;

use ip_dotnet::Calendar;

use super::{Field, FromSystem, Named, group_sizes};

fn locale(name: &str, read: &dyn Fn(Field) -> Option<String>) -> Locale {
    super::locale(name, read).locale
}

/// A system with the Persian calendar, whose names are told apart by their calendar.
fn persian(field: Field) -> Option<String> {
    Some(match field {
        Field::Calendar => "22".to_owned(),
        Field::Month(month) => format!("locale {month}"),
        Field::Of(calendar, Named::Month(month)) => format!("{calendar} month {month}"),
        Field::Of(calendar, Named::ShortMonth(month)) => format!("{calendar} short {month}"),
        Field::Of(calendar, Named::GenitiveMonth(month)) => format!("{calendar} of {month}"),
        Field::Of(calendar, Named::Era) => format!("{calendar} era"),
        _ => return None,
    })
}

fn found_without(missing: Named, name: &str) -> FromSystem {
    super::locale(name, &|field| match field {
        Field::Of(22, part) if part == missing => Some(String::new()),
        _ => persian(field),
    })
}

/// Deduced: the values are made up.
#[test]
fn the_names_are_those_of_the_calendar_in_use_even_for_a_held_language() {
    for name in ["fa-IR", "it-IT"] {
        let found = super::locale(name, &persian);
        assert_eq!(found.calendar_given_up, None);
        let dates = found.locale.dates;
        assert_eq!(dates.calendar, Calendar::Persian);
        assert_eq!(dates.month_names[0], "22 month 0");
        assert_eq!(dates.month_genitive_names[0], "22 of 0");
        assert_eq!(dates.abbreviated_month_names[0], "22 short 0");
        // Without a genitive of its own, the name of the same calendar.
        assert_eq!(dates.abbreviated_month_genitive_names[0], "22 short 0");
        assert_eq!(dates.era_name, "22 era");
    }
}

#[test]
fn a_calendar_with_a_name_missing_is_given_up_for_the_gregorian_one_whole() {
    for missing in [Named::Month(11), Named::ShortMonth(0), Named::Era] {
        let found = found_without(missing, "fa-IR");
        assert_eq!(found.calendar_given_up, Some(22), "{missing:?}");
        let dates = found.locale.dates;
        assert_eq!(dates.calendar, Calendar::Gregorian);
        assert_eq!(dates.month_names[11], "1 month 11");
        assert_eq!(dates.era_name, "1 era");
        let italian = found_without(missing, "it-IT").locale.dates;
        assert_eq!(italian.month_names, Locale::IT_IT.dates.month_names);
        assert_eq!(italian.era_name, Locale::IT_IT.dates.era_name);
    }
}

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
    let found = locale("es-ES", &spanish);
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

/// Observed with `tools/oracle/user-locale-windows` under Wine for a German user who
/// changed nothing.
#[test]
fn a_held_language_is_what_the_system_says_even_if_nothing_was_changed() {
    let found = locale("de-DE", &|field| match field {
        Field::ShortDate => Some("d.M.yyyy".to_owned()),
        Field::Digits => Some("2".to_owned()),
        _ => None,
    });
    assert_eq!(found.dates.short_date_pattern, "d.M.yyyy");
    assert_eq!(found.numbers.decimal_digits, 2);
}

/// Observed with the same program for an Italian user who emptied AM and PM and wrote
/// patterns of their own; the names and the month patterns stay those of ICU.
#[test]
fn a_held_language_takes_all_but_its_names_from_the_system() {
    let found = locale("it-IT", &|field| match field {
        Field::Am | Field::Pm => Some(String::new()),
        Field::Grouping => Some("3;2;0".to_owned()),
        Field::ShortDate => Some("d-M-yy".to_owned()),
        Field::LongTime => Some("H.mm.ss".to_owned()),
        Field::MonthDay | Field::YearMonth => Some("M".to_owned()),
        _ => spanish(field),
    });
    let dates = &found.dates;
    assert_eq!(dates.am_designator, "");
    assert_eq!(dates.pm_designator, "");
    assert_eq!(*found.numbers.group_sizes, [3, 2]);
    assert_eq!(dates.date_separator, "-");
    assert_eq!(dates.time_separator, ".");
    assert_eq!(dates.day_names, Locale::IT_IT.dates.day_names);
    let held = &Locale::IT_IT.dates;
    assert_eq!(dates.month_day_pattern, held.month_day_pattern);
    assert_eq!(dates.year_month_pattern, held.year_month_pattern);
}

#[test]
fn french_canada_separates_the_time_with_a_colon() {
    let found = locale("fr-CA", &|field| match field {
        Field::LongTime => Some("HH' h 'mm".to_owned()),
        _ => None,
    });
    assert_eq!(found.dates.time_separator, ":");
}

#[test]
fn the_groups_of_windows_become_those_of_dotnet() {
    assert_eq!(group_sizes("3;0"), [3]);
    assert_eq!(group_sizes("3;2;0"), [3, 2]);
    assert_eq!(group_sizes("3"), [3, 0]);
    assert_eq!(group_sizes("0"), [0]);
}
