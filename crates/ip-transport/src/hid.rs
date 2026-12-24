//! HID reports.
//!
//! The report number is never part of `data` or of a buffer: the implementation
//! adds and strips the byte that the system or `hidapi` wants. HidSharp keeps it
//! at index 0, so index `n` of a C# report is index `n - 1` here.

use std::num::NonZeroU8;

use crate::{ReportLengths, Timeout, TransportError};

/// Which report of a device.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReportId {
    /// The device has one report of each type and no number.
    Unnumbered,
    /// A numbered report.
    Numbered(NonZeroU8),
}

impl ReportId {
    /// The report of this number byte; zero means unnumbered.
    #[must_use]
    pub const fn from_number_byte(number: u8) -> Self {
        match NonZeroU8::new(number) {
            Some(number) => Self::Numbered(number),
            None => Self::Unnumbered,
        }
    }

    /// The byte that goes before the data on the system interface.
    #[must_use]
    pub const fn number_byte(self) -> u8 {
        match self {
            Self::Unnumbered => 0,
            Self::Numbered(number) => number.get(),
        }
    }
}

/// An input report that has been read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InputReport {
    /// Number of the report.
    pub id: ReportId,
    /// Data bytes written to the buffer.
    pub len: usize,
}

/// An open HID interface.
pub trait HidTransport: Send {
    /// Report sizes of the interface, without the number byte.
    fn report_lengths(&self) -> ReportLengths;

    /// Sends an output report.
    fn write_report(
        &mut self,
        id: ReportId,
        data: &[u8],
        timeout: Timeout,
    ) -> Result<(), TransportError>;

    /// Waits for the next input report.
    fn read_report(
        &mut self,
        buffer: &mut [u8],
        timeout: Timeout,
    ) -> Result<InputReport, TransportError>;

    /// Sends a feature report.
    fn set_feature(
        &mut self,
        id: ReportId,
        data: &[u8],
        timeout: Timeout,
    ) -> Result<(), TransportError>;

    /// Asks for a feature report and returns the data bytes received.
    fn get_feature(
        &mut self,
        id: ReportId,
        buffer: &mut [u8],
        timeout: Timeout,
    ) -> Result<usize, TransportError>;
}
