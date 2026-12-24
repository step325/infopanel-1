//! The fields of a locale as `GetLocaleInfoEx` gives them.

use std::ptr;

use windows_sys::Win32::Globalization as nls;

use crate::locale::system::{Field, FromSystem, Named, locale};

/// Longer than every value asked for.
const LENGTH: usize = 128;

/// The `LCTYPE` of a field. The names of days and months are numbered in a row, days
/// from Monday.
fn kind(field: Field) -> u32 {
    let genitive = nls::LOCALE_RETURN_GENITIVE_NAMES;
    match field {
        Field::Decimal => nls::LOCALE_SDECIMAL,
        Field::Group => nls::LOCALE_STHOUSAND,
        Field::Grouping => nls::LOCALE_SGROUPING,
        Field::Negative => nls::LOCALE_SNEGATIVESIGN,
        Field::Digits => nls::LOCALE_IDIGITS,
        Field::Day(day) => nls::LOCALE_SDAYNAME1 + day,
        Field::ShortDay(day) => nls::LOCALE_SABBREVDAYNAME1 + day,
        Field::Month(month) => nls::LOCALE_SMONTHNAME1 + month,
        Field::GenitiveMonth(month) => (nls::LOCALE_SMONTHNAME1 + month) | genitive,
        Field::ShortMonth(month) => nls::LOCALE_SABBREVMONTHNAME1 + month,
        Field::ShortGenitiveMonth(month) => (nls::LOCALE_SABBREVMONTHNAME1 + month) | genitive,
        Field::Am => nls::LOCALE_S1159,
        Field::Pm => nls::LOCALE_S2359,
        Field::ShortDate => nls::LOCALE_SSHORTDATE,
        Field::LongDate => nls::LOCALE_SLONGDATE,
        Field::ShortTime => nls::LOCALE_SSHORTTIME,
        Field::LongTime => nls::LOCALE_STIMEFORMAT,
        Field::MonthDay => nls::LOCALE_SMONTHDAY,
        Field::YearMonth => nls::LOCALE_SYEARMONTH,
        Field::Calendar => nls::LOCALE_ICALENDARTYPE,
        // Not asked of the locale: see `calendar_kind`.
        Field::Of(_, part) => calendar_kind(part),
    }
}

/// The `CALTYPE` of a name of a calendar. The months are numbered in a row.
fn calendar_kind(part: Named) -> u32 {
    let genitive = nls::CAL_RETURN_GENITIVE_NAMES;
    match part {
        Named::Month(month) => nls::CAL_SMONTHNAME1 + month,
        Named::GenitiveMonth(month) => (nls::CAL_SMONTHNAME1 + month) | genitive,
        Named::ShortMonth(month) => nls::CAL_SABBREVMONTHNAME1 + month,
        Named::ShortGenitiveMonth(month) => (nls::CAL_SABBREVMONTHNAME1 + month) | genitive,
        Named::Era => nls::CAL_SERASTRING,
    }
}

/// A field of the locale `name`, of that of the user without one, with the choices the
/// user made, which only the locale of the user has.
fn read(name: Option<&[u16]>, field: Field) -> Option<String> {
    let name = name.map_or(ptr::null(), <[u16]>::as_ptr);
    let mut value = [0_u16; LENGTH];
    let into = value.as_mut_ptr();
    let written = if let Field::Of(calendar, _) = field {
        let (reserved, number) = (ptr::null(), ptr::null_mut());
        // SAFETY: `name` is null or ends with a zero, the buffer is as long as said and
        // no number is asked for.
        unsafe {
            nls::GetCalendarInfoEx(
                name,
                calendar,
                reserved,
                kind(field),
                into,
                LENGTH as i32,
                number,
            )
        }
    } else {
        // SAFETY: `name` is null or ends with a zero, and the buffer is as long as said.
        unsafe { nls::GetLocaleInfoEx(name, kind(field), into, LENGTH as i32) }
    };
    // The count includes the closing zero.
    let length = usize::try_from(written).ok()?.checked_sub(1)?;
    Some(String::from_utf16_lossy(&value[..length.min(LENGTH)]))
}

/// The locale of the user, whom the system calls `name`.
pub(in crate::system) fn of_user(name: &str) -> Option<FromSystem> {
    read(None, Field::Decimal)?;
    Some(locale(name, &|field| read(None, field)))
}

/// What Wine says of its own tables of locales: not observed on Windows.
#[cfg(test)]
mod tests {
    use ip_dotnet::{
        Calendar, DateTimeValue, DayOfWeek, NumberFormat, format_date_time, format_number,
    };

    use super::{Field, locale, read};
    use crate::system::windows::wide;

    fn christmas_eve(name: &str) -> String {
        let wide = wide(name);
        let found = locale(name, &|field| read(Some(&wide), field)).locale;
        let at = DateTimeValue {
            year: 2026,
            month: 12,
            day: 24,
            hour: 15,
            minute: 5,
            second: 0,
            ticks: 0,
            day_of_week: DayOfWeek::Thursday,
            offset_minutes: 60,
        };
        let said = format_date_time(&at, "d MMMM yyyy g", &found.dates);
        said.unwrap_or_default()
    }

    /// As .NET writes them with `tools/oracle/user-locale-windows` under Wine.
    #[test]
    fn month_and_era_are_those_of_the_calendar_in_use_under_wine() {
        assert_eq!(christmas_eve("th-TH"), "24 ธันวาคม 2569 พ.ศ.");
        assert_eq!(christmas_eve("ja-JP"), "24 12月 2026 西暦");
        assert_eq!(christmas_eve("ar-SA"), "24 ديسمبر 2026 م");
        assert_eq!(christmas_eve("es-ES"), "24 diciembre 2026 d. C.");
    }

    /// Wine holds Persian months and the Gregorian era for the Persian calendar, so the
    /// date is Gregorian whole. .NET writes with ICU `3 دی 1405 ه‍.ش.`: what Windows
    /// holds is to be observed there.
    #[test]
    fn the_persian_date_is_gregorian_whole_under_wine_to_be_observed_on_windows() {
        assert_eq!(christmas_eve("fa-IR"), "24 دسامبر 2026 م.");
    }

    /// The calendar is given, as a user who chose it would: Wine answers for Um al-Qura
    /// with the Gregorian months (to be observed on Windows), and for the Persian
    /// calendar of a Spanish user with an error.
    #[test]
    fn a_calendar_the_system_has_no_names_for_is_given_up_whole_under_wine() {
        for (name, number, month) in [("ar-SA", "23", "ديسمبر"), ("es-ES", "22", "diciembre")]
        {
            let wide = wide(name);
            let found = locale(name, &|field| match field {
                Field::Calendar => Some(number.to_owned()),
                _ => read(Some(&wide), field),
            });
            assert_eq!(found.calendar_given_up, number.parse().ok());
            let dates = &found.locale.dates;
            assert_eq!(dates.calendar, Calendar::Gregorian);
            assert_eq!(dates.month_genitive_names[11], month);
        }
    }

    #[test]
    fn another_language_is_read_from_the_system_under_wine() {
        let name = wide("es-ES");
        let spanish = locale("es-ES", &|field| read(Some(&name), field)).locale;
        let number = format_number(27.4, &NumberFormat::Fixed(Some(1)), &spanish.numbers);
        assert_eq!(number, "27,4");
        let at = DateTimeValue {
            year: 2026,
            month: 12,
            day: 24,
            hour: 15,
            minute: 5,
            second: 0,
            ticks: 0,
            day_of_week: DayOfWeek::Thursday,
            offset_minutes: 60,
        };
        let day = format_date_time(&at, "dddd dd MMMM", &spanish.dates);
        assert_eq!(day.ok().as_deref(), Some("jueves 24 diciembre"));
    }
}
