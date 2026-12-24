use std::borrow::Cow;

use super::DateTimeCulture;
use crate::DateFormatError;

/// What a format string stands for, once a standard letter has been expanded.
pub(super) struct Resolved<'a> {
    pub pattern: Cow<'a, str>,
    pub culture: &'a DateTimeCulture,
    /// `U` shows the universal time.
    pub universal: bool,
}

const ROUND_TRIP: &str = "yyyy'-'MM'-'dd'T'HH':'mm':'ss.fffffffK";
const RFC1123: &str = "ddd, dd MMM yyyy HH':'mm':'ss 'GMT'";
const SORTABLE: &str = "yyyy'-'MM'-'dd'T'HH':'mm':'ss";
const UNIVERSAL_SORTABLE: &str = "yyyy'-'MM'-'dd HH':'mm':'ss'Z'";

/// Tells the two kinds of format apart, as `DateTimeFormat.Format` does.
pub(super) fn resolve<'a>(
    format: &'a str,
    culture: &'a DateTimeCulture,
) -> Result<Resolved<'a>, DateFormatError> {
    let mut chars = format.chars();
    let letter = match (chars.next(), chars.next()) {
        (None, _) => 'G',
        // A character outside the BMP is two units long for .NET: a custom pattern.
        (Some(only), None) if only.len_utf16() == 1 => only,
        _ => return Ok(local(Cow::Borrowed(format), culture)),
    };
    if let Some(pattern) = fixed(letter) {
        // These are the same in every culture, names included.
        return Ok(local(Cow::Borrowed(pattern), &DateTimeCulture::INVARIANT));
    }
    let pattern = of_culture(letter, culture).ok_or(DateFormatError::UnknownStandard(letter))?;
    Ok(Resolved {
        universal: letter == 'U',
        ..local(pattern, culture)
    })
}

fn local<'a>(pattern: Cow<'a, str>, culture: &'a DateTimeCulture) -> Resolved<'a> {
    Resolved {
        pattern,
        culture,
        universal: false,
    }
}

fn fixed(letter: char) -> Option<&'static str> {
    match letter {
        'o' | 'O' => Some(ROUND_TRIP),
        'r' | 'R' => Some(RFC1123),
        's' => Some(SORTABLE),
        'u' => Some(UNIVERSAL_SORTABLE),
        _ => None,
    }
}

fn of_culture<'a>(letter: char, culture: &'a DateTimeCulture) -> Option<Cow<'a, str>> {
    let single = |pattern: &'a str| Some(Cow::Borrowed(pattern));
    let joined = |date: &str, time: &str| Some(Cow::Owned(format!("{date} {time}")));
    match letter {
        'd' => single(&culture.short_date_pattern),
        'D' => single(&culture.long_date_pattern),
        'f' => joined(&culture.long_date_pattern, &culture.short_time_pattern),
        'F' | 'U' => single(&culture.full_date_time_pattern),
        'g' => joined(&culture.short_date_pattern, &culture.short_time_pattern),
        'G' => joined(&culture.short_date_pattern, &culture.long_time_pattern),
        'm' | 'M' => single(&culture.month_day_pattern),
        't' => single(&culture.short_time_pattern),
        'T' => single(&culture.long_time_pattern),
        'y' | 'Y' => single(&culture.year_month_pattern),
        _ => None,
    }
}
