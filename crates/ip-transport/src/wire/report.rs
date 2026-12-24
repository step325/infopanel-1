//! The number byte that the system puts in front of a HID report.

use crate::ReportId;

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
