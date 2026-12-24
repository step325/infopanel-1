//! The fields of a locale as `GetLocaleInfoEx` gives them.

use std::ptr;

use ip_eval::Locale;
use windows_sys::Win32::Globalization as nls;

use crate::locale::system::{Field, locale};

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
        Field::DateSeparator => nls::LOCALE_SDATE,
        Field::TimeSeparator => nls::LOCALE_STIME,
        Field::ShortDate => nls::LOCALE_SSHORTDATE,
        Field::LongDate => nls::LOCALE_SLONGDATE,
        Field::ShortTime => nls::LOCALE_SSHORTTIME,
        Field::LongTime => nls::LOCALE_STIMEFORMAT,
        Field::MonthDay => nls::LOCALE_SMONTHDAY,
        Field::YearMonth => nls::LOCALE_SYEARMONTH,
        Field::Calendar => nls::LOCALE_ICALENDARTYPE,
    }
}

/// A field of the locale `name`, of that of the user without one; with or without the
/// choices the user made, which only the locale of the user has.
fn read(name: Option<&[u16]>, field: Field, overrides: bool) -> Option<String> {
    let name = name.map_or(ptr::null(), <[u16]>::as_ptr);
    let without = if overrides {
        0
    } else {
        nls::LOCALE_NOUSEROVERRIDE
    };
    let mut value = [0_u16; LENGTH];
    // SAFETY: `name` is null or ends with a zero, and the buffer is as long as said.
    let written = unsafe {
        nls::GetLocaleInfoEx(
            name,
            kind(field) | without,
            value.as_mut_ptr(),
            LENGTH as i32,
        )
    };
    // The count includes the closing zero.
    let length = usize::try_from(written).ok()?.checked_sub(1)?;
    Some(String::from_utf16_lossy(&value[..length.min(LENGTH)]))
}

/// The locale of the user, whom the system calls `name`.
pub(in crate::system) fn of_user(name: &str) -> Option<Locale> {
    read(None, Field::Decimal, true)?;
    Some(locale(name, &|field, overrides| {
        read(None, field, overrides)
    }))
}

/// What Wine says of its own tables of locales: not observed on Windows.
#[cfg(test)]
mod tests {
    use ip_dotnet::{DateTimeValue, DayOfWeek, NumberFormat, format_date_time, format_number};

    use super::{locale, read};
    use crate::system::windows::wide;

    #[test]
    fn another_language_is_read_from_the_system_under_wine() {
        let name = wide("es-ES");
        let spanish = locale("es-ES", &|field, overrides| {
            read(Some(&name), field, overrides)
        });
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
