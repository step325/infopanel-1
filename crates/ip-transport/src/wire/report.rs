//! The number byte that the system puts in front of a HID report.

use std::io::Write;

use crate::fault::hid_io;
use crate::{ReportId, TransportError};

/// A report as the system takes it: the number byte, then the data.
#[must_use]
pub fn with_number(id: ReportId, data: &[u8]) -> Vec<u8> {
    let mut report = Vec::with_capacity(data.len() + 1);
    report.push(id.number_byte());
    report.extend_from_slice(data);
    report
}

/// An input report as `hidapi` hands it: the number first only if the reports
/// of the device are numbered, on Windows as on Linux.
#[must_use]
pub fn split_report(numbered: bool, raw: &[u8]) -> (ReportId, &[u8]) {
    match raw {
        [number, data @ ..] if numbered => (ReportId::from_number_byte(*number), data),
        data => (ReportId::Unnumbered, data),
    }
}

/// Sends a report, number byte first, in one write of the system, filled with
/// zeros up to the `output` data bytes of the longest report of the interface,
/// as `WriteFile` of Windows wants it. Zero `output` leaves it as it is.
pub fn write_whole(
    sink: &mut impl Write,
    report: &[u8],
    output: usize,
) -> Result<(), TransportError> {
    let mut filled = report.to_vec();
    filled.resize(report.len().max(output + 1), 0);
    let written = sink.write(&filled).map_err(|error| hid_io(&error))?;
    match written < filled.len() {
        true => Err(TransportError::ShortWrite {
            expected: report.len().saturating_sub(1),
            // Without the number byte.
            written: written.min(report.len()).saturating_sub(1),
        }),
        false => Ok(()),
    }
}
