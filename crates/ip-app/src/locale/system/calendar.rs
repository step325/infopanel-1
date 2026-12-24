//! The calendar dates are counted in, with the names of the months and of the era that go
//! with it: a date never has the number of one calendar and the name of another.

use ip_dotnet::{Calendar, DateTimeCulture};

use super::{Field, Named, Read, set, set_all};

/// `CAL_GREGORIAN`, `CAL_THAI`, `CAL_PERSIAN` and `CAL_UMALQURA`.
const GREGORIAN: u32 = 1;
const THAI: u32 = 7;
const PERSIAN: u32 = 22;
const UM_AL_QURA: u32 = 23;

/// What a calendar other than the Gregorian one cannot do without.
struct Names {
    months: [String; 12],
    genitive: [String; 12],
    short: [String; 12],
    short_genitive: [String; 12],
    era: String,
}

fn given(read: &Read<'_>, calendar: u32, part: Named) -> Option<String> {
    read(Field::Of(calendar, part)).filter(|text| !text.is_empty())
}

fn twelve(read: &Read<'_>, calendar: u32, part: fn(u32) -> Named) -> Option<[String; 12]> {
    let found = (0..12).map(|month| given(read, calendar, part(month)));
    found.collect::<Option<Vec<_>>>()?.try_into().ok()
}

/// The names the system has for `calendar`, `None` if it does not have them. An era that
/// is the Gregorian one was not given: Wine gives it for the Persian calendar. It also
/// answers for Um al-Qura with the Gregorian months, which are not names of that calendar.
fn names_of(read: &Read<'_>, calendar: u32) -> Option<Names> {
    let months = twelve(read, calendar, Named::Month)?;
    let short = twelve(read, calendar, Named::ShortMonth)?;
    let era = given(read, calendar, Named::Era)?;
    if given(read, GREGORIAN, Named::Era).as_ref() == Some(&era) {
        return None;
    }
    let lunar_or_solar = matches!(calendar, PERSIAN | UM_AL_QURA);
    if lunar_or_solar && twelve(read, GREGORIAN, Named::Month).as_ref() == Some(&months) {
        return None;
    }
    let or = |part: fn(u32) -> Named, names: &[String; 12]| {
        let mut found = names.clone();
        for (month, name) in (0..).zip(&mut found) {
            if let Some(genitive) = given(read, calendar, part(month)) {
                *name = genitive;
            }
        }
        found
    };
    Some(Names {
        genitive: or(Named::GenitiveMonth, &months),
        short_genitive: or(Named::ShortGenitiveMonth, &short),
        months,
        short,
        era,
    })
}

fn write(culture: &mut DateTimeCulture, names: Names) {
    culture.month_names = names.months.map(Into::into);
    culture.month_genitive_names = names.genitive.map(Into::into);
    culture.abbreviated_month_names = names.short.map(Into::into);
    culture.abbreviated_month_genitive_names = names.short_genitive.map(Into::into);
    culture.era_name = names.era.into();
}

/// The Gregorian names over those `culture` has, as far as the system gives them.
fn gregorian(culture: &mut DateTimeCulture, read: &Read<'_>) {
    let month = |part| given(read, GREGORIAN, part);
    set_all(&mut culture.month_names, |n| month(Named::Month(n)));
    set_all(&mut culture.month_genitive_names, |n| {
        month(Named::GenitiveMonth(n))
    });
    set_all(&mut culture.abbreviated_month_names, |n| {
        month(Named::ShortMonth(n))
    });
    set_all(&mut culture.abbreviated_month_genitive_names, |n| {
        month(Named::ShortGenitiveMonth(n))
    });
    set(&mut culture.era_name, month(Named::Era));
}

/// Sets the calendar of the user and its names; a language that is held keeps those it
/// has for the Gregorian calendar. Gives the number of a calendar that is not reproduced,
/// or whose names the system does not have, and was given up for the Gregorian one.
pub(super) fn set_calendar(
    culture: &mut DateTimeCulture,
    held: bool,
    read: &Read<'_>,
) -> Option<u32> {
    let number = read(Field::Calendar).and_then(|text| text.parse().ok());
    let number: u32 = number.unwrap_or(GREGORIAN);
    let reproduced = match number {
        THAI => Some(Calendar::ThaiBuddhist),
        PERSIAN => Some(Calendar::Persian),
        UM_AL_QURA => Some(Calendar::UmAlQura),
        _ => None,
    };
    culture.calendar = Calendar::Gregorian;
    if let Some(calendar) = reproduced
        && let Some(names) = names_of(read, number)
    {
        culture.calendar = calendar;
        write(culture, names);
        return None;
    }
    if !held {
        gregorian(culture, read);
    }
    (number != GREGORIAN).then_some(number)
}
