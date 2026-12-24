//! `EnumDisplayMonitors` and `GetMonitorInfo`, as `ScreenHelper.cs:108-135`.

use std::io;
use std::ptr;

use windows_sys::Win32::Foundation::{LPARAM, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFOEXW,
};
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows_sys::Win32::UI::WindowsAndMessaging::MONITORINFOF_PRIMARY;
use windows_sys::core::BOOL;

use crate::error::system;
use crate::{Monitor, PlatformError, Rect, from_wide};

pub(super) mod names;

/// Adds one monitor to the list that `found` points to.
unsafe extern "system" fn collect(monitor: HMONITOR, _: HDC, _: *mut RECT, found: LPARAM) -> BOOL {
    // SAFETY: `found` is the list that `handles` lends for the whole enumeration, on
    // this thread, and nothing else touches it meanwhile.
    let found = unsafe { &mut *(found as *mut Vec<HMONITOR>) };
    found.push(monitor);
    1
}

fn handles() -> Result<Vec<HMONITOR>, PlatformError> {
    let mut found: Vec<HMONITOR> = Vec::new();
    let list = (&raw mut found) as LPARAM;
    // SAFETY: `collect` receives `list`, which outlives the call.
    let listed = unsafe { EnumDisplayMonitors(ptr::null_mut(), ptr::null(), Some(collect), list) };
    if listed == 0 {
        return Err(system("list the monitors")(io::Error::last_os_error()));
    }
    Ok(found)
}

fn rect(of: RECT) -> Rect {
    Rect {
        x: of.left,
        y: of.top,
        width: of.right - of.left,
        height: of.bottom - of.top,
    }
}

fn dpi(monitor: HMONITOR) -> u32 {
    let (mut across, mut down) = (0, 0);
    // SAFETY: both receive one number.
    let result = unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut across, &mut down) };
    if result < 0 { 96 } else { across }
}

/// Nothing for a monitor unplugged since it was listed.
fn describe(monitor: HMONITOR) -> Option<Monitor> {
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    // SAFETY: the size says that the whole extended structure can be written.
    if unsafe { GetMonitorInfoW(monitor, (&raw mut info).cast()) } == 0 {
        return None;
    }
    Some(Monitor {
        device_name: from_wide(&info.szDevice),
        friendly_name: None,
        bounds: rect(info.monitorInfo.rcMonitor),
        work_area: rect(info.monitorInfo.rcWork),
        dpi: dpi(monitor),
        primary: info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0,
    })
}

pub(super) fn enumerate() -> Result<Vec<Monitor>, PlatformError> {
    Ok(handles()?.into_iter().filter_map(describe).collect())
}
