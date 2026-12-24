//! The language of the user, for the dates and the numbers of the elements.
//!
//! Only the four languages that `ip-dotnet` holds as .NET reports them are reproduced:
//! `it-IT`, `en-US`, `de-DE` and `fr-FR`, without the choices the user may have made in
//! the settings of Windows. Another language is written as `en-US`, keeping its own rules
//! of upper and lower case.

use std::borrow::Cow;

use ip_dotnet::{Culture, DateTimeCulture};
use ip_eval::Locale;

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

/// The locale of the language a system calls `name`, and whether it is reproduced.
pub fn for_name(name: &str) -> (Locale, bool) {
    let name = plain(name);
    let known = preset(&name);
    let reproduced = known.is_some();
    let (numbers, dates) = known.unwrap_or((Culture::EN_US, DateTimeCulture::EN_US));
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
    use ip_eval::Locale;

    use super::for_name;

    #[test]
    fn the_four_languages_are_found_however_the_system_writes_them() {
        let (italian, known) = for_name("it_IT.UTF-8");
        assert!(known);
        assert_eq!(italian, Locale::IT_IT);
        assert_eq!(for_name("en-US").0, Locale::EN_US);
        assert_eq!(for_name("de-DE").0.numbers.decimal_separator, ",");
        assert_eq!(for_name("fr_FR@euro").0.dates.day_names[1], "lundi");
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
