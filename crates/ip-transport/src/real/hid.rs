//! HID reports over `hidapi`, whose writes and feature reports have no deadline
//! of their own: every call runs on the thread of the device.

mod output;

use std::ffi::CString;
use std::time::Duration;

use hidapi::{HidApi, HidError};

use self::output::{Node, WRITE_MARGIN};

use crate::deadline::Guarded;
use crate::fault::{hid_io, hid_message};
use crate::real::refusal;
use crate::wire::{report_layout, split_report, with_number};
use crate::{
    DeviceInfo, HidTransport, InputReport, ReportId, ReportLengths, Timeout, TransportError,
};

/// Longest report descriptor of HID.
const DESCRIPTOR: usize = 4096;
/// What the thread is given beyond the deadline `hidapi` itself keeps.
const MARGIN: Duration = Duration::from_millis(500);

struct Hid {
    device: Guarded<Node>,
    lengths: ReportLengths,
    numbered: bool,
}

fn hid_error(error: HidError) -> TransportError {
    match error {
        HidError::IoError { error } => hid_io(&error),
        HidError::IncompleteSendError { sent, all } => TransportError::ShortWrite {
            expected: all,
            written: sent,
        },
        other => {
            let message = other.to_string();
            hid_message(&message).unwrap_or(TransportError::System(message))
        }
    }
}

pub(super) fn open(info: &DeviceInfo) -> Result<Box<dyn HidTransport>, TransportError> {
    let path = CString::new(info.path.as_str());
    let path = path.map_err(|_| TransportError::InvalidRequest("path with a zero byte"))?;
    let api = HidApi::new().map_err(hid_error)?;
    // `hidapi` loses the code of a failed opening.
    let device = api
        .open_path(&path)
        .map_err(|error| refusal(&info.path).unwrap_or_else(|| hid_error(error)))?;
    let mut descriptor = [0; DESCRIPTOR];
    let length = device.get_report_descriptor(&mut descriptor);
    let layout = report_layout(&descriptor[..length.map_err(hid_error)?]);
    Ok(Box::new(Hid {
        lengths: info.report_lengths.unwrap_or(layout.lengths),
        numbered: layout.numbered,
        device: Guarded::new(Node::new(device, &info.path)),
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
        let output = self.lengths.output;
        self.device.run_beyond(timeout, WRITE_MARGIN, move |node| {
            node.send(&report, output, timeout)
        })
    }

    fn read_report(
        &mut self,
        buffer: &mut [u8],
        timeout: Timeout,
    ) -> Result<InputReport, TransportError> {
        let size = self.lengths.input.max(buffer.len()) + 1;
        let wait = i32::try_from(timeout.as_millis()).unwrap_or(i32::MAX);
        let raw = self.device.run_beyond(timeout, MARGIN, move |node| {
            let mut raw = vec![0; size];
            let length = node.device.read_timeout(&mut raw, wait);
            let length = length.map_err(hid_error)?;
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
        self.device.run(timeout, move |node| {
            let sent = node.device.send_feature_report(&report);
            sent.map_err(hid_error)
        })
    }

    fn get_feature(
        &mut self,
        id: ReportId,
        buffer: &mut [u8],
        timeout: Timeout,
    ) -> Result<usize, TransportError> {
        let size = self.lengths.feature.max(buffer.len()) + 1;
        let raw = self.device.run(timeout, move |node| {
            let mut raw = vec![0; size];
            raw[0] = id.number_byte();
            let length = node.device.get_feature_report(&mut raw);
            let length = length.map_err(hid_error)?;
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
