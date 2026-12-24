//! The connected devices of Windows, each with the place and the identifier of
//! the USB device it belongs to.

mod bulk;
mod hid;
mod scsi;
mod serial;

use crate::{DeviceInfo, TransportError, TransportKind};

/// The USB devices LibUsbDotNet would not list for want of a raw USB driver.
pub(crate) fn without_usb_driver() -> Result<Vec<DeviceInfo>, TransportError> {
    bulk::without_driver()
}

pub(crate) fn list(kind: TransportKind) -> Result<Vec<DeviceInfo>, TransportError> {
    match kind {
        TransportKind::Bulk => bulk::list(),
        TransportKind::Hid => hid::list(),
        TransportKind::Serial => serial::list(),
        TransportKind::Scsi => scsi::list(),
    }
}
