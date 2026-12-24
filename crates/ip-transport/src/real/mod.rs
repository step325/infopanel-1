//! The list and the opening of the devices of this system, over the real
//! libraries and calls. Each kind is behind its feature; without it, listing and
//! opening answer [`TransportError::Unsupported`].

#[cfg(feature = "bulk")]
mod bulk;
#[cfg(feature = "hid")]
mod hid;
#[cfg(feature = "scsi")]
mod scsi;
#[cfg(feature = "serial")]
mod serial;
#[cfg(windows)]
mod windows;

use crate::deadline::within;
use crate::{
    BulkTransport, DeviceEnumerator, DeviceInfo, DeviceOpener, HidTransport, ScsiTransport,
    SerialSettings, SerialTransport, Timeout, TransportError, TransportKind,
};

/// Whether the crate was built with the feature of `kind`.
fn built(kind: TransportKind) -> bool {
    match kind {
        TransportKind::Bulk => cfg!(feature = "bulk"),
        TransportKind::Hid => cfg!(feature = "hid"),
        TransportKind::Serial => cfg!(feature = "serial"),
        TransportKind::Scsi => cfg!(feature = "scsi"),
    }
}

/// Why the system refuses to open `path` now, asked to it directly because the
/// libraries lose its code; none if it opens.
#[cfg(any(feature = "hid", all(windows, feature = "serial")))]
fn refusal(path: &str) -> Option<TransportError> {
    let opened = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(path);
    opened.err().map(|error| TransportError::from_io(&error))
}

#[cfg(target_os = "linux")]
fn list(kind: TransportKind) -> Result<Vec<DeviceInfo>, TransportError> {
    Ok(crate::system::Sysfs::new("/sys").devices(kind))
}

#[cfg(windows)]
fn list(kind: TransportKind) -> Result<Vec<DeviceInfo>, TransportError> {
    windows::list(kind)
}

#[cfg(not(any(windows, target_os = "linux")))]
fn list(_: TransportKind) -> Result<Vec<DeviceInfo>, TransportError> {
    Err(TransportError::Unsupported)
}

/// The devices connected to this computer.
#[derive(Debug, Default)]
pub struct SystemEnumerator;

impl DeviceEnumerator for SystemEnumerator {
    fn devices(
        &mut self,
        kind: TransportKind,
        timeout: Timeout,
    ) -> Result<Vec<DeviceInfo>, TransportError> {
        if !built(kind) {
            return Err(TransportError::Unsupported);
        }
        within(timeout, move || list(kind))
    }

    #[cfg(windows)]
    fn without_usb_driver(&mut self, timeout: Timeout) -> Result<Vec<DeviceInfo>, TransportError> {
        within(timeout, windows::without_usb_driver)
    }
}

/// Opens the devices a [`SystemEnumerator`] lists.
#[derive(Debug, Default)]
pub struct SystemOpener;

impl DeviceOpener for SystemOpener {
    fn open_bulk(
        &mut self,
        info: &DeviceInfo,
        interface: u8,
        timeout: Timeout,
    ) -> Result<Box<dyn BulkTransport>, TransportError> {
        let info = info.clone();
        #[cfg(feature = "bulk")]
        return within(timeout, move || bulk::open(&info, interface));
        #[cfg(not(feature = "bulk"))]
        Err(unsupported((info, interface, timeout)))
    }

    fn open_hid(
        &mut self,
        info: &DeviceInfo,
        timeout: Timeout,
    ) -> Result<Box<dyn HidTransport>, TransportError> {
        let info = info.clone();
        #[cfg(feature = "hid")]
        return within(timeout, move || hid::open(&info));
        #[cfg(not(feature = "hid"))]
        Err(unsupported((info, timeout)))
    }

    fn open_serial(
        &mut self,
        info: &DeviceInfo,
        settings: &SerialSettings,
        timeout: Timeout,
    ) -> Result<Box<dyn SerialTransport>, TransportError> {
        let (info, settings) = (info.clone(), *settings);
        #[cfg(feature = "serial")]
        return within(timeout, move || serial::open(&info, &settings));
        #[cfg(not(feature = "serial"))]
        Err(unsupported((info, settings, timeout)))
    }

    fn open_scsi(
        &mut self,
        info: &DeviceInfo,
        timeout: Timeout,
    ) -> Result<Box<dyn ScsiTransport>, TransportError> {
        let info = info.clone();
        #[cfg(feature = "scsi")]
        return within(timeout, move || scsi::open(&info));
        #[cfg(not(feature = "scsi"))]
        Err(unsupported((info, timeout)))
    }
}

/// The answer of a kind left out of the build, which takes its arguments.
#[cfg(not(all(
    feature = "bulk",
    feature = "hid",
    feature = "serial",
    feature = "scsi"
)))]
fn unsupported<T>(_unused: T) -> TransportError {
    TransportError::Unsupported
}
