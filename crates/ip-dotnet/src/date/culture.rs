use std::borrow::Cow;

use super::{Calendar, names};

/// The parts of a .NET `DateTimeFormatInfo` that date formats depend on.
///
/// The presets hold what .NET 8 reports with no user overrides and the ICU 72.1 that
/// Microsoft ships; a locale read from the system is built field by field, because the
/// parts change with the ICU version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DateTimeCulture {
    /// How years, months and days are counted. The names and the patterns below must
    /// be those the culture has for this calendar.
    pub calendar: Calendar,
    /// `dddd`, from Sunday.
    pub day_names: [Cow<'static, str>; 7],
    /// `ddd`, from Sunday.
    pub abbreviated_day_names: [Cow<'static, str>; 7],
    /// `MMMM` away from a day number.
    pub month_names: [Cow<'static, str>; 12],
    /// `MMMM` beside a day number.
    pub month_genitive_names: [Cow<'static, str>; 12],
    /// `MMM` away from a day number.
    pub abbreviated_month_names: [Cow<'static, str>; 12],
    /// `MMM` beside a day number.
    pub abbreviated_month_genitive_names: [Cow<'static, str>; 12],
    /// `tt` before noon.
    pub am_designator: Cow<'static, str>,
    /// `tt` from noon.
    pub pm_designator: Cow<'static, str>,
    /// `g`.
    pub era_name: Cow<'static, str>,
    /// What `/` writes.
    pub date_separator: Cow<'static, str>,
    /// What `:` writes.
    pub time_separator: Cow<'static, str>,
    /// Standard format `d`.
    pub short_date_pattern: Cow<'static, str>,
    /// Standard format `D`.
    pub long_date_pattern: Cow<'static, str>,
    /// Standard format `t`.
    pub short_time_pattern: Cow<'static, str>,
    /// Standard format `T`.
    pub long_time_pattern: Cow<'static, str>,
    /// Standard formats `F` and `U`.
    pub full_date_time_pattern: Cow<'static, str>,
    /// Standard formats `M` and `m`.
    pub month_day_pattern: Cow<'static, str>,
    /// Standard formats `Y` and `y`.
    pub year_month_pattern: Cow<'static, str>,
}

impl DateTimeCulture {
    /// `CultureInfo.InvariantCulture`.
    pub const INVARIANT: Self = Self {
        calendar: Calendar::Gregorian,
        day_names: names::EN_DAYS,
        abbreviated_day_names: names::EN_SHORT_DAYS,
        month_names: names::EN_MONTHS,
        month_genitive_names: names::EN_MONTHS,
        abbreviated_month_names: names::EN_SHORT_MONTHS,
        abbreviated_month_genitive_names: names::EN_SHORT_MONTHS,
        am_designator: Cow::Borrowed("AM"),
        pm_designator: Cow::Borrowed("PM"),
        era_name: Cow::Borrowed("A.D."),
        date_separator: Cow::Borrowed("/"),
        time_separator: Cow::Borrowed(":"),
        short_date_pattern: Cow::Borrowed("MM/dd/yyyy"),
        long_date_pattern: Cow::Borrowed("dddd, dd MMMM yyyy"),
        short_time_pattern: Cow::Borrowed("HH:mm"),
        long_time_pattern: Cow::Borrowed("HH:mm:ss"),
        full_date_time_pattern: Cow::Borrowed("dddd, dd MMMM yyyy HH:mm:ss"),
        month_day_pattern: Cow::Borrowed("MMMM dd"),
        year_month_pattern: Cow::Borrowed("yyyy MMMM"),
    };

    /// English, United States. Newer ICU versions, such as 78, put a narrow no-break
    /// space (U+202F) before AM and PM.
    pub const EN_US: Self = Self {
        calendar: Calendar::Gregorian,
        day_names: names::EN_DAYS,
        abbreviated_day_names: names::EN_SHORT_DAYS,
        month_names: names::EN_MONTHS,
        month_genitive_names: names::EN_MONTHS,
        abbreviated_month_names: names::EN_SHORT_MONTHS,
        abbreviated_month_genitive_names: names::EN_SHORT_MONTHS,
        am_designator: Cow::Borrowed("AM"),
        pm_designator: Cow::Borrowed("PM"),
        era_name: Cow::Borrowed("AD"),
        date_separator: Cow::Borrowed("/"),
        time_separator: Cow::Borrowed(":"),
        short_date_pattern: Cow::Borrowed("M/d/yyyy"),
        long_date_pattern: Cow::Borrowed("dddd, MMMM d, yyyy"),
        short_time_pattern: Cow::Borrowed("h:mm tt"),
        long_time_pattern: Cow::Borrowed("h:mm:ss tt"),
        full_date_time_pattern: Cow::Borrowed("dddd, MMMM d, yyyy h:mm:ss tt"),
        month_day_pattern: Cow::Borrowed("MMMM d"),
        year_month_pattern: Cow::Borrowed("MMMM yyyy"),
    };

    /// Italian, Italy.
    pub const IT_IT: Self = Self {
        calendar: Calendar::Gregorian,
        day_names: names::IT_DAYS,
        abbreviated_day_names: names::IT_SHORT_DAYS,
        month_names: names::IT_MONTHS,
        month_genitive_names: names::IT_MONTHS,
        abbreviated_month_names: names::IT_SHORT_MONTHS,
        abbreviated_month_genitive_names: names::IT_SHORT_MONTHS,
        am_designator: Cow::Borrowed("AM"),
        pm_designator: Cow::Borrowed("PM"),
        era_name: Cow::Borrowed("d.C."),
        date_separator: Cow::Borrowed("/"),
        time_separator: Cow::Borrowed(":"),
        short_date_pattern: Cow::Borrowed("dd/MM/yyyy"),
        long_date_pattern: Cow::Borrowed("dddd d MMMM yyyy"),
        short_time_pattern: Cow::Borrowed("HH:mm"),
        long_time_pattern: Cow::Borrowed("HH:mm:ss"),
        full_date_time_pattern: Cow::Borrowed("dddd d MMMM yyyy HH:mm:ss"),
        month_day_pattern: Cow::Borrowed("d MMMM"),
        year_month_pattern: Cow::Borrowed("MMMM yyyy"),
    };

    /// German, Germany: abbreviated months differ beside a day number.
    pub const DE_DE: Self = Self {
        calendar: Calendar::Gregorian,
        day_names: names::DE_DAYS,
        abbreviated_day_names: names::DE_SHORT_DAYS,
        month_names: names::DE_MONTHS,
        month_genitive_names: names::DE_MONTHS,
        abbreviated_month_names: names::DE_SHORT_MONTHS,
        abbreviated_month_genitive_names: names::DE_SHORT_GENITIVE_MONTHS,
        am_designator: Cow::Borrowed("AM"),
        pm_designator: Cow::Borrowed("PM"),
        era_name: Cow::Borrowed("n. Chr."),
        date_separator: Cow::Borrowed("."),
        time_separator: Cow::Borrowed(":"),
        short_date_pattern: Cow::Borrowed("dd.MM.yyyy"),
        long_date_pattern: Cow::Borrowed("dddd, d. MMMM yyyy"),
        short_time_pattern: Cow::Borrowed("HH:mm"),
        long_time_pattern: Cow::Borrowed("HH:mm:ss"),
        full_date_time_pattern: Cow::Borrowed("dddd, d. MMMM yyyy HH:mm:ss"),
        month_day_pattern: Cow::Borrowed("d. MMMM"),
        year_month_pattern: Cow::Borrowed("MMMM yyyy"),
    };

    /// French, France.
    pub const FR_FR: Self = Self {
        calendar: Calendar::Gregorian,
        day_names: names::FR_DAYS,
        abbreviated_day_names: names::FR_SHORT_DAYS,
        month_names: names::FR_MONTHS,
        month_genitive_names: names::FR_MONTHS,
        abbreviated_month_names: names::FR_SHORT_MONTHS,
        abbreviated_month_genitive_names: names::FR_SHORT_MONTHS,
        am_designator: Cow::Borrowed("AM"),
        pm_designator: Cow::Borrowed("PM"),
        era_name: Cow::Borrowed("ap. J.-C."),
        date_separator: Cow::Borrowed("/"),
        time_separator: Cow::Borrowed(":"),
        short_date_pattern: Cow::Borrowed("dd/MM/yyyy"),
        long_date_pattern: Cow::Borrowed("dddd d MMMM yyyy"),
        short_time_pattern: Cow::Borrowed("HH:mm"),
        long_time_pattern: Cow::Borrowed("HH:mm:ss"),
        full_date_time_pattern: Cow::Borrowed("dddd d MMMM yyyy HH:mm:ss"),
        month_day_pattern: Cow::Borrowed("d MMMM"),
        year_month_pattern: Cow::Borrowed("MMMM yyyy"),
    };
}
