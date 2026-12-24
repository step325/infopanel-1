//! The language of the user, for the dates and the numbers of the elements.
//!
//! Four languages are held by `ip-dotnet` as .NET reports them: `it-IT`, `en-US`,
//! `de-DE` and `fr-FR`. On Windows the system gives the others and, for the user, all but
//! the names of the held four ([`system`]). Elsewhere another language is written as the
//! held one of the same language, else as `en-US`, keeping its own rules of upper and
//! lower case.

use std::borrow::Cow;

use ip_dotnet::{Culture, DateTimeCulture};
use ip_eval::Locale;

#[cfg(any(windows, test))]
pub(crate) mod system;

/// The name .NET gives to what a system calls `name`: `it_IT.UTF-8` is `it-IT`, and the
/// language `C` is the invariant one, with no name.
fn plain(name: &str) -> String {
    let name = name.split(['.', '@']).next().unwrap_or_default();
    match name {
        "C" | "POSIX" => String::new(),
        _ => name.replace('_', "-"),
    }
}

fn preset(name: &str) -> Option<(Culture, DateTimeCulture)> {
    Some(match name {
        "it-IT" => (Culture::IT_IT, DateTimeCulture::IT_IT),
        "en-US" => (Culture::EN_US, DateTimeCulture::EN_US),
        "de-DE" => (Culture::DE_DE, DateTimeCulture::DE_DE),
        "fr-FR" => (Culture::FR_FR, DateTimeCulture::FR_FR),
        "" => (Culture::INVARIANT, DateTimeCulture::INVARIANT),
        _ => return None,
    })
}

/// The held language that stands in for `name`.
pub fn stand_in(name: &str) -> &'static str {
    match plain(name).split('-').next() {
        Some("it") => "it-IT",
        Some("de") => "de-DE",
        Some("fr") => "fr-FR",
        _ => "en-US",
    }
}

/// The locale a held language stands in with. German and Italian of Switzerland write
/// numbers with a point and an apostrophe, as .NET 8 reports them.
fn nearest(name: &str) -> (Culture, DateTimeCulture) {
    let held = preset(stand_in(name));
    let (numbers, dates) = held.unwrap_or((Culture::EN_US, DateTimeCulture::EN_US));
    let numbers = match name {
        "de-CH" | "it-CH" => Culture {
            group_separator: Cow::Borrowed("'"),
            ..Culture::EN_US
        },
        _ => numbers,
    };
    (numbers, dates)
}

/// The locale of the language a system calls `name`, without asking the system for its
/// parts, and whether it is reproduced.
pub fn for_name(name: &str) -> (Locale, bool) {
    let name = plain(name);
    let held = preset(&name);
    let reproduced = held.is_some();
    let (numbers, dates) = held.unwrap_or_else(|| nearest(&name));
    let locale = Locale {
        name: Cow::Owned(name),
        numbers,
        dates,
    };
    (locale, reproduced)
}

/// The language of the user of this system, as the system calls it.
pub fn system_name() -> String {
    crate::system::language()
}

#[cfg(test)]
mod tests {
    use ip_dotnet::{DateTimeValue, DayOfWeek, NumberFormat, format_date_time, format_number};
    use ip_eval::Locale;

    use super::for_name;

    fn thursday() -> DateTimeValue {
        DateTimeValue {
            year: 2026,
            month: 12,
            day: 24,
            hour: 15,
            minute: 5,
            second: 0,
            ticks: 0,
            day_of_week: DayOfWeek::Thursday,
            offset_minutes: 60,
        }
    }

    #[test]
    fn the_four_languages_are_found_however_the_system_writes_them() {
        let (italian, known) = for_name("it_IT.UTF-8");
        assert!(known);
        assert_eq!(italian, Locale::IT_IT);
        assert_eq!(for_name("en-US").0, Locale::EN_US);
        assert_eq!(for_name("de-DE").0.numbers.decimal_separator, ",");
        assert_eq!(for_name("fr_FR@euro").0.dates.day_names[1], "lundi");
    }

    /// Expected texts observed with `tools/oracle/user-locale`.
    #[test]
    fn a_neighbour_of_a_held_language_is_written_as_it() {
        let written = |name: &str| {
            let (locale, reproduced) = for_name(name);
            assert!(!reproduced);
            let number = format_number(27.4, &NumberFormat::Fixed(Some(1)), &locale.numbers);
            let day = format_date_time(&thursday(), "dddd", &locale.dates);
            format!("{number} {}", day.unwrap_or_default())
        };
        assert_eq!(written("de-AT"), "27,4 Donnerstag");
        assert_eq!(written("de_CH.UTF-8"), "27.4 Donnerstag");
        assert_eq!(written("it-CH"), "27.4 giovedì");
        assert_eq!(written("fr-CA"), "27,4 jeudi");
        assert_eq!(for_name("it-CH").0.numbers.group_separator, "'");
    }

    #[test]
    fn the_language_of_c_is_the_invariant_one_and_another_is_written_as_english() {
        assert_eq!(for_name("C.UTF-8").0, Locale::INVARIANT);
        let (turkish, known) = for_name("tr_TR");
        assert!(!known);
        assert_eq!(turkish.name, "tr-TR");
        assert_eq!(turkish.numbers, Locale::EN_US.numbers);
    }
}
