//! The calls of Windows.

pub(super) mod locale;
pub(super) mod process;

use std::ptr;
use std::sync::OnceLock;

use windows_sys::Win32::Foundation::{FALSE, SYSTEMTIME, TRUE};
use windows_sys::Win32::Globalization::GetUserDefaultLocaleName;
use windows_sys::Win32::System::Console::{
    CTRL_CLOSE_EVENT, CTRL_LOGOFF_EVENT, CTRL_SHUTDOWN_EVENT, SetConsoleCtrlHandler,
};
use windows_sys::Win32::System::SystemInformation::GetLocalTime;
use windows_sys::Win32::System::Time::{GetTimeZoneInformation, TIME_ZONE_INFORMATION};
use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
use windows_sys::core::BOOL;

use crate::clock::Moment;

/// `TIME_ZONE_ID_STANDARD` and `TIME_ZONE_ID_DAYLIGHT`.
const STANDARD_TIME: u32 = 1;
const DAYLIGHT_TIME: u32 = 2;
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

pub(super) fn local_time() -> Moment {
    let mut now = SYSTEMTIME::default();
    // SAFETY: the structure is written by the call.
    unsafe { GetLocalTime(&mut now) };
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
