//! The bytes exchanged with the system: SCSI pass-through blocks of Windows and
//! Linux, storage strings and HID report descriptors.

mod descriptor;
mod report;
mod sgio;
mod sptd;
mod strings;

pub use descriptor::{ReportLayout, report_layout};
pub use report::{split_report, with_number, write_whole};
pub use sgio::{SgPointers, sg_header, sg_outcome};
pub use sptd::{SPTD_LENGTH, sptd_buffer, sptd_outcome};
pub use strings::{inquiry, parse_descriptor, parse_inquiry, storage_query};

/// Where the data of a SCSI command goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// No data.
    None,
    /// From the device.
    In,
    /// To the device.
    Out,
}
