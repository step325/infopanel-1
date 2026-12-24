/// Ticks of 100 nanoseconds in one second.
pub(super) const TICKS_PER_SECOND: u32 = 10_000_000;

const MINUTES_PER_DAY: i32 = 24 * 60;
const MAX_YEAR: u16 = 9999;

/// Day of the week, numbered as `System.DayOfWeek`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DayOfWeek {
    /// Sunday, 0 in .NET.
    Sunday,
    /// Monday, 1 in .NET.
    Monday,
    /// Tuesday, 2 in .NET.
    Tuesday,
    /// Wednesday, 3 in .NET.
    Wednesday,
    /// Thursday, 4 in .NET.
    Thursday,
    /// Friday, 5 in .NET.
    Friday,
    /// Saturday, 6 in .NET.
    Saturday,
}

impl DayOfWeek {
    const ALL: [Self; 7] = [
        Self::Sunday,
        Self::Monday,
        Self::Tuesday,
        Self::Wednesday,
        Self::Thursday,
        Self::Friday,
        Self::Saturday,
    ];

    fn shifted(self, days: i32) -> Self {
        Self::ALL[(self as i32 + days).rem_euclid(7) as usize]
    }
}

/// A local date and time, already broken into its parts by the caller.
///
/// The ranges are those of a .NET `DateTime`; values outside them produce meaningless
/// text but never a panic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateTimeValue {
    /// From 1 to 9999.
    pub year: u16,
    /// From 1 to 12.
    pub month: u8,
    /// From 1 to 31.
    pub day: u8,
    /// From 0 to 23.
    pub hour: u8,
    /// From 0 to 59.
    pub minute: u8,
    /// From 0 to 59.
    pub second: u8,
    /// Fraction of the second, in ticks of 100 nanoseconds.
    pub ticks: u32,
    /// Taken as given: it is not derived from the date.
    pub day_of_week: DayOfWeek,
    /// Local time minus universal time.
    pub offset_minutes: i16,
}

impl DateTimeValue {
    /// `DateTime.ToUniversalTime()`, which stops at the first and last instant.
    pub(super) fn to_universal(self) -> Self {
        let local = i32::from(self.hour) * 60 + i32::from(self.minute);
        let total = local - i32::from(self.offset_minutes);
        let days = total.div_euclid(MINUTES_PER_DAY);
        let minutes = total.rem_euclid(MINUTES_PER_DAY);
        let mut result = Self {
            hour: (minutes / 60) as u8,
            minute: (minutes % 60) as u8,
            offset_minutes: 0,
            ..self
        };
        for _ in 0..days.abs() {
            let moved = if days < 0 {
                result.step_back()
            } else {
                result.step_forward()
            };
            if !moved {
                return result.clamped(days < 0);
            }
        }
        result.day_of_week = self.day_of_week.shifted(days);
        result
    }

    fn step_back(&mut self) -> bool {
        if self.day > 1 {
            self.day -= 1;
        } else if self.month > 1 {
            self.month -= 1;
            self.day = days_in_month(self.year, self.month);
        } else if self.year > 1 {
            (self.year, self.month, self.day) = (self.year - 1, 12, 31);
        } else {
            return false;
        }
        true
    }

    fn step_forward(&mut self) -> bool {
        if self.day < days_in_month(self.year, self.month) {
            self.day += 1;
        } else if self.month < 12 {
            (self.month, self.day) = (self.month + 1, 1);
        } else if self.year < MAX_YEAR {
            (self.year, self.month, self.day) = (self.year + 1, 1, 1);
        } else {
            return false;
        }
        true
    }

    /// `DateTime.MinValue` or `DateTime.MaxValue`.
    fn clamped(self, first: bool) -> Self {
        let (hour, minute, ticks, day_of_week) = if first {
            (0, 0, 0, DayOfWeek::Monday)
        } else {
            (23, 59, TICKS_PER_SECOND - 1, DayOfWeek::Friday)
        };
        Self {
            hour,
            minute,
            second: if first { 0 } else { 59 },
            ticks,
            day_of_week,
            ..self
        }
    }
}

/// Whether a Gregorian year has a 29 February.
pub(super) fn is_leap(year: u16) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

/// Position of a date in its Gregorian year, from 1. The month is from 1 to 12.
pub(super) fn day_of_year(year: u16, month: u8, day: u8) -> u32 {
    let before: u32 = (1..month).map(|m| u32::from(days_in_month(year, m))).sum();
    before + u32::from(day)
}

/// Length of a Gregorian month.
pub(super) fn days_in_month(year: u16, month: u8) -> u8 {
    match month {
        2 => 28 + u8::from(is_leap(year)),
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}
