//! The Persian calendar of .NET, which follows the astronomical new year. The days it
//! falls on are those printed by `tools/oracle/dates` rather than computed here.

use super::value::{days_in_month, is_leap};

/// First Gregorian year of the table.
const FIRST_YEAR: u16 = 1800;

/// The new year of each Gregorian year from 1800 to 2300, as days after 20 March.
const NEW_YEARS: &[u8; 501] = b"\
    11121112111211121112111211121111111111111111111111111111111111110111011101110111\
    01110111011101110011112211221122112211221122112211121112111211121112111211121112\
    11111111111111111111111111111111111101110111011101110111011101110111001100110011\
    00110011001100110011000100010001000100010001000100010000000011111111111111111111\
    11110111011101110111011101110111011100110011001100110011001100110011001100010001\
    11121112111211121112111111111111111111111111111111111111011101110111011101110111\
    011101110011001100111";

/// Days of the six months of 31 days that open the year.
const FIRST_HALF: u32 = 186;

/// Year, month and day of a Gregorian date, or `None` outside the table.
pub(super) fn from_gregorian(year: u16, month: u8, day: u8) -> Option<(u16, u8, u8)> {
    if !(1..=12).contains(&month) {
        return None;
    }
    let before: u32 = (1..month).map(|m| u32::from(days_in_month(year, m))).sum();
    let ordinal = before + u32::from(day);
    let start = new_year(year)?;
    let (persian, elapsed) = if ordinal >= start {
        (year - 621, ordinal - start)
    } else {
        let previous = year - 1;
        let length = 365 + u32::from(is_leap(previous));
        (year - 622, ordinal + length - new_year(previous)?)
    };
    let (month, day) = if elapsed < FIRST_HALF {
        (elapsed / 31 + 1, elapsed % 31 + 1)
    } else {
        let rest = elapsed - FIRST_HALF;
        (rest / 30 + 7, rest % 30 + 1)
    };
    Some((persian, u8::try_from(month).ok()?, u8::try_from(day).ok()?))
}

/// Day of the Gregorian year, from 1, on which the Persian year starts.
fn new_year(year: u16) -> Option<u32> {
    let index = usize::from(year.checked_sub(FIRST_YEAR)?);
    let after = NEW_YEARS.get(index)?.checked_sub(b'0')?;
    let march = 31 + 28 + u32::from(is_leap(year));
    Some(march + 20 + u32::from(after))
}
