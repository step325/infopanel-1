//! `ShowThousandsSeparator`: the C# reads its own text back and writes it grouped.
//!
//! The C# reads it under the invariant culture whatever culture wrote it, so that `12,3`
//! becomes `123`. That loses data and is not copied: the text is read as it was written.
//! What is written is the same as in the C#, always the invariant culture.

use ip_dotnet::{Culture, NumberFormat, format_number, parse_number_any};

use crate::Locale;

/// Groups a number this program wrote with the decimal separator of the user.
pub(crate) fn group_number(text: String, locale: &Locale) -> String {
    let readable = text.replace(&*locale.numbers.decimal_separator, ".");
    grouped(&readable).unwrap_or(text)
}

/// Groups the text of a plugin, unless one of its commas is not a thousands separator.
pub(crate) fn group_text(text: &str) -> String {
    let changed = commas_group(text).then(|| grouped(text)).flatten();
    changed.unwrap_or_else(|| text.to_owned())
}

/// The number in `text` with as many decimals as it has, grouped; `None` if it is not one.
fn grouped(text: &str) -> Option<String> {
    let value = parse_number_any(text)?;
    let decimals = text
        .split_once('.')
        .map_or(0, |(_, after)| after.encode_utf16().count());
    let format = NumberFormat::Number(Some(u32::try_from(decimals).ok()?));
    Some(format_number(value, &format, &Culture::INVARIANT))
}

/// Whether every comma before the decimal point separates groups of three digits.
fn commas_group(text: &str) -> bool {
    let whole = text.split('.').next().unwrap_or_default();
    let mut groups = whole.split(',');
    let first = groups.next().unwrap_or_default();
    let digits = &first[first.trim_end_matches(|c: char| c.is_ascii_digit()).len()..];
    let leads = (1..=3).contains(&digits.len()) && !digits.starts_with('0');
    let mut rest = groups.peekable();
    if rest.peek().is_none() {
        return true;
    }
    leads && rest.all(|group| group.bytes().take_while(u8::is_ascii_digit).count() == 3)
}
