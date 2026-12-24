use super::value::DateTimeValue;
use super::{persian, um_al_qura};

/// Years the Buddhist era is ahead of the Gregorian one.
const BUDDHIST_OFFSET: u16 = 543;

/// The calendar a .NET culture counts dates with (`DateTimeFormatInfo.Calendar`).
///
/// These are the calendars that are the default of some culture with ICU. Which one a
/// culture gets depends on the ICU version: `ar-SA` counts in Um al-Qura with the ICU
/// 72.1 that Microsoft ships and in the Gregorian calendar with ICU 78. A user can
/// choose others on Windows, such as Hijri or Japanese, which are not reproduced.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Calendar {
    /// The calendar of almost every culture.
    Gregorian,
    /// Gregorian days and months with the years of the Buddhist era, as in `th-TH`.
    ThaiBuddhist,
    /// The solar calendar of Iran and Afghanistan, as in `fa-IR`. Dates before the new
    /// year of 1800 or after the year 2300 stay Gregorian.
    Persian,
    /// The lunar calendar of Saudi Arabia, as in `ar-SA`. Dates before 30 April 1900 or
    /// after 16 November 2077, where .NET throws, stay Gregorian.
    UmAlQura,
}

impl Calendar {
    /// The same instant with year, month and day counted in this calendar.
    pub(super) fn convert(self, value: DateTimeValue) -> DateTimeValue {
        let date = match self {
            Self::Gregorian => None,
            Self::ThaiBuddhist => {
                let year = value.year.saturating_add(BUDDHIST_OFFSET);
                Some((year, value.month, value.day))
            }
            Self::Persian => persian::from_gregorian(value.year, value.month, value.day),
            Self::UmAlQura => um_al_qura::from_gregorian(value.year, value.month, value.day),
        };
        date.map_or(value, |(year, month, day)| DateTimeValue {
            year,
            month,
            day,
            ..value
        })
    }
}
