//! The output reports, which go out in two different ways.
//!
//! On Windows `hidapi` 2.6.7 waits one second for a `WriteFile` whatever the
//! deadline, then gives an error and leaves the write under way
//! (`windows_native/mod.rs`, `fn write`). So the report goes through a
//! synchronous handle of our own: its deadline is that of the thread of the
//! device, and a write past it ends the device.

use hidapi::HidDevice;

use crate::TransportError;

/// What the thread of a HID interface owns.
pub(super) struct Node {
    pub(super) device: HidDevice,
    /// Where the output reports go, opened at the first one.
    #[cfg(windows)]
    path: String,
    #[cfg(windows)]
    writer: Option<std::fs::File>,
}

#[cfg(windows)]
impl Node {
    pub(super) fn new(device: HidDevice, path: &str) -> Self {
        Self {
            device,
            path: path.to_owned(),
            writer: None,
        }
    }

    /// `output` is the data length of the longest output report.
    pub(super) fn send(&mut self, report: &[u8], output: usize) -> Result<(), TransportError> {
        let writer = match self.writer.take() {
            Some(open) => open,
            None => std::fs::OpenOptions::new()
                .write(true)
                .open(&self.path)
                .map_err(|error| TransportError::from_io(&error))?,
        };
        crate::wire::write_whole(self.writer.insert(writer), report, output)
    }
}

#[cfg(not(windows))]
impl Node {
    pub(super) fn new(device: HidDevice, _path: &str) -> Self {
        Self { device }
    }

    /// `hidraw` takes a report as long as it is.
    pub(super) fn send(&mut self, report: &[u8], _output: usize) -> Result<(), TransportError> {
        let written = self.device.write(report).map_err(super::hid_error)?;
        match written > 0 && written < report.len() {
            true => Err(TransportError::ShortWrite {
                expected: report.len() - 1,
                written: written - 1,
            }),
            false => Ok(()),
        }
    }
}
