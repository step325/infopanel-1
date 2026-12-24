//! HID reports over `hidapi`, whose writes and feature reports have no deadline
//! of their own: every call runs on the thread of the device.

use std::ffi::CString;

use hidapi::{HidApi, HidDevice, HidError};

use crate::deadline::Guarded;
use crate::wire::{report_layout, split_report, with_number};
use crate::{
    DeviceInfo, HidTransport, InputReport, ReportId, ReportLengths, Timeout, TransportError,
};

/// Longest report descriptor of HID.
const DESCRIPTOR: usize = 4096;
/// What the thread is given beyond the deadline `hidapi` itself keeps.
const MARGIN: u32 = 500;

struct Hid {
    device: Guarded<HidDevice>,
    lengths: ReportLengths,
    numbered: bool,
}

fn hid_error(error: HidError) -> TransportError {
    match error {
        HidError::IoError { error } => TransportError::from_io(&error),
        HidError::IncompleteSendError { sent, all } => TransportError::ShortWrite {
            expected: all,
            written: sent,
        },
        // The message of the Linux backend for a device unplugged.
        other if other.to_string().contains("disconnected") => TransportError::Disconnected,
        other => TransportError::System(other.to_string()),
    }
}

pub(super) fn open(info: &DeviceInfo) -> Result<Box<dyn HidTransport>, TransportError> {
    let path = CString::new(info.path.as_str());
    let path = path.map_err(|_| TransportError::InvalidRequest("path with a zero byte"))?;
    let api = HidApi::new().map_err(hid_error)?;
    let device = api.open_path(&path).map_err(hid_error)?;
    let mut descriptor = [0; DESCRIPTOR];
    let length = device.get_report_descriptor(&mut descriptor);
    let layout = report_layout(&descriptor[..length.map_err(hid_error)?]);
    Ok(Box::new(Hid {
        lengths: info.report_lengths.unwrap_or(layout.lengths),
        numbered: layout.numbered,
        device: Guarded::new(device),
    }))
}

fn check_length(length: usize, limit: usize) -> Result<(), TransportError> {
    match limit > 0 && length > limit {
        true => Err(TransportError::InvalidRequest(
            "report longer than the descriptor allows",
        )),
        false => Ok(()),
    }
}

impl HidTransport for Hid {
    fn report_lengths(&self) -> ReportLengths {
        self.lengths
    }

    fn write_report(
        &mut self,
        id: ReportId,
        data: &[u8],
        timeout: Timeout,
    ) -> Result<(), TransportError> {
        check_length(data.len(), self.lengths.output)?;
        let report = with_number(id, data);
        self.device.run(timeout, move |device| {
            let written = device.write(&report).map_err(hid_error)?;
            // Zero is what Windows says of a write that ended at once.
            match written > 0 && written < report.len() {
                true => Err(TransportError::ShortWrite {
                    expected: report.len() - 1,
                    written: written - 1,
                }),
                false => Ok(()),
            }
        })
    }

    fn read_report(
        &mut self,
        buffer: &mut [u8],
        timeout: Timeout,
    ) -> Result<InputReport, TransportError> {
        let size = self.lengths.input.max(buffer.len()) + 1;
        let millis = timeout.as_millis();
        let outer = Timeout::from_millis(millis + MARGIN);
        let raw = self.device.run(outer, move |device| {
            let mut raw = vec![0; size];
            let wait = i32::try_from(millis).unwrap_or(i32::MAX);
            let length = device.read_timeout(&mut raw, wait).map_err(hid_error)?;
            raw.truncate(length);
            match length {
                0 => Err(TransportError::Timeout { transferred: 0 }),
                _ => Ok(raw),
            }
        })?;
        let (id, data) = split_report(self.numbered, &raw);
        let len = data.len().min(buffer.len());
        buffer[..len].copy_from_slice(&data[..len]);
        Ok(InputReport { id, len })
    }

    fn set_feature(
        &mut self,
        id: ReportId,
        data: &[u8],
        timeout: Timeout,
    ) -> Result<(), TransportError> {
        check_length(data.len(), self.lengths.feature)?;
        let report = with_number(id, data);
        self.device.run(timeout, move |device| {
            device.send_feature_report(&report).map_err(hid_error)
        })
    }

    fn get_feature(
        &mut self,
        id: ReportId,
        buffer: &mut [u8],
        timeout: Timeout,
    ) -> Result<usize, TransportError> {
        let size = self.lengths.feature.max(buffer.len()) + 1;
        let raw = self.device.run(timeout, move |device| {
            let mut raw = vec![0; size];
            raw[0] = id.number_byte();
            let length = device.get_feature_report(&mut raw).map_err(hid_error)?;
            raw.truncate(length);
            Ok(raw)
        })?;
        // The number byte comes back in front, also for an unnumbered report.
        let data = raw.get(1..).unwrap_or_default();
        let len = data.len().min(buffer.len());
        buffer[..len].copy_from_slice(&data[..len]);
        Ok(len)
    }
}
