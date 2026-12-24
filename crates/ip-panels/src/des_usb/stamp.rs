//! The time and date the packets carry, both local.

use ip_transport::WallTime;

const DAY: i64 = 86_400_000;

fn local_millis(wall: WallTime) -> i64 {
    wall.unix_millis as i64 + i64::from(wall.utc_offset_seconds) * 1000
}

/// What the time field of a command counts from.
#[derive(Debug, Clone, Copy)]
pub(super) enum TimeBase {
    /// The local time of day (`ScreenDevice.PrepareCommandHeader`).
    LocalMidnight,
    /// `UtcNow - AppStartTime` of the Lian Li, from the instant of
    /// [`lian_li_origin`]. It grows past one day.
    Since(i64),
}

impl TimeBase {
    /// The milliseconds of a command sent at `wall`.
    pub(super) fn millis(self, wall: WallTime) -> u32 {
        match self {
            Self::LocalMidnight => local_millis(wall).rem_euclid(DAY) as u32,
            Self::Since(origin) => (wall.unix_millis as i64 - origin) as u32,
        }
    }
}

/// `DateTime.Today.AddDays(-1)` at `wall`, which the C# then subtracts from
/// `UtcNow`: the local midnight of the day before, read as if it were UTC.
pub(super) fn lian_li_origin(wall: WallTime) -> i64 {
    let local = local_millis(wall);
    local - local.rem_euclid(DAY) - DAY
}

/// Year, month and day of a count of days since 1970-01-01 (the algorithm of
/// Howard Hinnant).
fn civil(days: i64) -> (i64, i64, i64) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day = shifted.rem_euclid(146_097);
    let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
    let day = day - (365 * year + year / 4 - year / 100);
    // Months counted from March.
    let month = (5 * day + 2) / 153;
    let day = day - (153 * month + 2) / 5 + 1;
    let month = if month < 10 { month + 3 } else { month - 9 };
    (year + era * 400 + i64::from(month <= 2), month, day)
}

/// The arguments of the clock command (`LianLiUsbScreenDevice.SyncClockOnly`):
/// year high byte first, month, day, hour, minute, second and a 2.
pub(super) fn clock_args(wall: WallTime) -> [u8; 8] {
    let local = local_millis(wall);
    let (year, month, day) = civil(local.div_euclid(DAY));
    let seconds = local.rem_euclid(DAY) / 1000;
    let [high, low] = (year as u16).to_be_bytes();
    [
        high,
        low,
        month as u8,
        day as u8,
        (seconds / 3600) as u8,
        (seconds / 60 % 60) as u8,
        (seconds % 60) as u8,
        2,
    ]
}
