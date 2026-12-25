//! The calls of Windows.

pub(super) mod console;
pub(super) mod hook;
pub(super) mod locale;
pub(super) mod process;

use std::ptr;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use windows_sys::Win32::Foundation::{FALSE, FILETIME, SYSTEMTIME, TRUE};
use windows_sys::Win32::Globalization::GetUserDefaultLocaleName;
use windows_sys::Win32::System::Console::{
    CTRL_CLOSE_EVENT, CTRL_LOGOFF_EVENT, CTRL_SHUTDOWN_EVENT, SetConsoleCtrlHandler,
};
use windows_sys::Win32::System::SystemInformation::GetLocalTime;
use windows_sys::Win32::System::Time::{
    FileTimeToSystemTime, GetTimeZoneInformation, SystemTimeToTzSpecificLocalTime,
    TIME_ZONE_INFORMATION,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
use windows_sys::core::BOOL;

use crate::clock::Moment;

/// `TIME_ZONE_ID_STANDARD` and `TIME_ZONE_ID_DAYLIGHT`.
const STANDARD_TIME: u32 = 1;
const DAYLIGHT_TIME: u32 = 2;
/// 1 January 1970 in the units of a `FILETIME`, 100 ns from 1601.
const UNIX_IN_TICKS: u64 = 116_444_736_000_000_000;
/// `LOCALE_NAME_MAX_LENGTH`.
const NAME_LENGTH: usize = 85;

type Asked = Box<dyn Fn(bool) + Send + Sync>;

static ASKED: OnceLock<Asked> = OnceLock::new();

pub(super) fn language() -> String {
    let mut name = [0_u16; NAME_LENGTH];
    // SAFETY: the buffer is as long as the length given.
    let written = unsafe { GetUserDefaultLocaleName(name.as_mut_ptr(), NAME_LENGTH as i32) };
    // The count includes the closing zero.
    let length = usize::try_from(written).unwrap_or(0).saturating_sub(1);
    String::from_utf16_lossy(&name[..length.min(NAME_LENGTH)])
}

/// Local time minus universal time: the opposite of the bias of the time zone.
fn offset_minutes() -> i32 {
    let mut zone = TIME_ZONE_INFORMATION::default();
    // SAFETY: the structure is written by the call.
    let season = unsafe { GetTimeZoneInformation(&mut zone) };
    let extra = match season {
        STANDARD_TIME => zone.StandardBias,
        DAYLIGHT_TIME => zone.DaylightBias,
        _ => 0,
    };
    -(zone.Bias + extra)
}

/// The universal time `at`, as the clock of this computer read it: with the daylight
/// saving of that moment, not of now.
pub(super) fn local_time_of(at: SystemTime) -> Option<Moment> {
    let since = at.duration_since(UNIX_EPOCH).ok()?;
    let ticks = u64::try_from(since.as_nanos() / 100).ok()? + UNIX_IN_TICKS;
    let written = FILETIME {
        dwLowDateTime: ticks as u32,
        dwHighDateTime: (ticks >> 32) as u32,
    };
    let (mut universal, mut local) = (SYSTEMTIME::default(), SYSTEMTIME::default());
    // SAFETY: both structures are read and written by the call alone.
    let converted = unsafe {
        FileTimeToSystemTime(&written, &mut universal) != FALSE
            && SystemTimeToTzSpecificLocalTime(ptr::null(), &universal, &mut local) != FALSE
    };
    converted.then(|| moment(&local))
}

fn moment(now: &SYSTEMTIME) -> Moment {
    Moment {
        year: now.wYear.into(),
        month: now.wMonth.into(),
        day: now.wDay.into(),
        hour: now.wHour.into(),
        minute: now.wMinute.into(),
        second: now.wSecond.into(),
        ticks: u32::from(now.wMilliseconds) * 10_000,
        weekday: now.wDayOfWeek.into(),
        offset_minutes: offset_minutes(),
    }
}

pub(super) fn local_time() -> Moment {
    let mut now = SYSTEMTIME::default();
    // SAFETY: the structure is written by the call.
    unsafe { GetLocalTime(&mut now) };
    moment(&now)
}

/// Called by Windows on a thread of its own.
unsafe extern "system" fn control(kind: u32) -> BOOL {
    let Some(asked) = ASKED.get() else {
        return FALSE;
    };
    asked(matches!(
        kind,
        CTRL_CLOSE_EVENT | CTRL_LOGOFF_EVENT | CTRL_SHUTDOWN_EVENT
    ));
    TRUE
}

pub(super) fn on_console_end(asked: Asked) {
    if ASKED.set(asked).is_ok() {
        // It fails without a console, and then nothing is closed that way.
        // SAFETY: `control` lives as long as the program.
        unsafe { SetConsoleCtrlHandler(Some(control), TRUE) };
    }
}

pub(super) fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

pub(super) fn notify(message: &str) {
    let (text, title) = (wide(message), wide("InfoPanel"));
    // SAFETY: both texts end with a zero and live until the box is closed.
    unsafe {
        MessageBoxW(
            ptr::null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}
