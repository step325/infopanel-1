//! The report lengths of a HID interface, as HidSharp reads them on Windows.
#![allow(unsafe_code)]

use std::fs::OpenOptions;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;

use windows_sys::Win32::Devices::HumanInterfaceDevice::{
    HIDP_CAPS, HIDP_STATUS_SUCCESS, HidD_FreePreparsedData, HidD_GetPreparsedData, HidP_GetCaps,
    PHIDP_PREPARSED_DATA,
};

use crate::ReportLengths;

/// Asks without reading or writing access, which keyboards refuse.
pub(super) fn report_lengths(path: &str) -> Option<ReportLengths> {
    let mut options = OpenOptions::new();
    options.access_mode(0).share_mode(3);
    let file = options.open(path).ok()?;
    let mut data: PHIDP_PREPARSED_DATA = 0;
    // SAFETY: the handle is open and `data` is where the call puts its pointer.
    if !unsafe { HidD_GetPreparsedData(file.as_raw_handle(), &mut data) } {
        return None;
    }
    // SAFETY: a zeroed `HIDP_CAPS` is valid, being made of integers.
    let mut caps: HIDP_CAPS = unsafe { std::mem::zeroed() };
    // SAFETY: `data` comes from `HidD_GetPreparsedData` and is not yet freed.
    let status = unsafe { HidP_GetCaps(data, &mut caps) };
    // SAFETY: freed once, and not used afterwards.
    unsafe { HidD_FreePreparsedData(data) };
    // The system counts the number byte.
    let data_of = |length: u16| usize::from(length.saturating_sub(1));
    (status == HIDP_STATUS_SUCCESS).then(|| ReportLengths {
        input: data_of(caps.InputReportByteLength),
        output: data_of(caps.OutputReportByteLength),
        feature: data_of(caps.FeatureReportByteLength),
    })
}
