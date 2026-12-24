//! The output reports, which go out in two different ways.
//!
//! On Windows `hidapi` 2.6.7 waits one second for a `WriteFile` whatever the
//! deadline, then gives an error and leaves the write under way
//! (`windows_native/mod.rs`, `fn write`). So the report goes through an
//! overlapped handle of our own, whose write is cancelled at the deadline: it
//! never reaches the panel later and the handle serves the next report.

#[cfg(windows)]
use std::os::windows::fs::OpenOptionsExt;

use hidapi::HidDevice;
#[cfg(windows)]
use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OVERLAPPED;

#[cfg(windows)]
use crate::real::windows::Deadlined;
use crate::{Timeout, TransportError};

/// What the thread is given beyond the deadline the write of Windows keeps.
#[cfg(windows)]
pub(super) const WRITE_MARGIN: std::time::Duration = super::MARGIN;
/// `hidraw` keeps no deadline of ours: that of the thread is the only one.
#[cfg(not(windows))]
pub(super) const WRITE_MARGIN: std::time::Duration = std::time::Duration::ZERO;

/// What the thread of a HID interface owns.
pub(super) struct Node {
    pub(super) device: HidDevice,
    /// Where the output reports go.
    #[cfg(windows)]
    writer: Writer,
}

/// The handle of our own on the interface, opened at the first report.
#[cfg(windows)]
struct Writer {
    path: String,
    file: Option<std::fs::File>,
}

#[cfg(windows)]
impl Writer {
    fn new(path: &str) -> Self {
        Self {
            path: path.to_owned(),
            file: None,
        }
    }

    /// `output` is the data length of the longest output report.
    fn send(
        &mut self,
        report: &[u8],
        output: usize,
        timeout: Timeout,
    ) -> Result<(), TransportError> {
        let file = match self.file.take() {
            Some(open) => open,
            None => std::fs::OpenOptions::new()
                .write(true)
                .custom_flags(FILE_FLAG_OVERLAPPED)
                .open(&self.path)
                .map_err(|error| TransportError::from_io(&error))?,
        };
        let file = self.file.insert(file);
        crate::wire::write_whole(&mut Deadlined { file, timeout }, report, output)
    }
}

#[cfg(windows)]
impl Node {
    pub(super) fn new(device: HidDevice, path: &str) -> Self {
        Self {
            device,
            writer: Writer::new(path),
        }
    }

    pub(super) fn send(
        &mut self,
        report: &[u8],
        output: usize,
        timeout: Timeout,
    ) -> Result<(), TransportError> {
        self.writer.send(report, output, timeout)
    }
}

#[cfg(not(windows))]
impl Node {
    pub(super) fn new(device: HidDevice, _path: &str) -> Self {
        Self { device }
    }

    /// `hidraw` takes a report as long as it is.
    pub(super) fn send(
        &mut self,
        report: &[u8],
        _output: usize,
        _timeout: Timeout,
    ) -> Result<(), TransportError> {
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

#[cfg(all(test, windows))]
mod tests;
