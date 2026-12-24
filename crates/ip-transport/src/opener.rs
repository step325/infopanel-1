//! Opening a listed device. The drivers open, close and open again through this
//! trait and never touch a USB or serial library.

use crate::{
    BulkTransport, DeviceInfo, HidTransport, ScsiTransport, SerialSettings, SerialTransport,
    Timeout, TransportError,
};

/// Turns a [`DeviceInfo`] into a transport. Dropping the transport closes it.
pub trait DeviceOpener: Send {
    /// Claims `interface` of a USB device and gives its bulk endpoints.
    fn open_bulk(
        &mut self,
        info: &DeviceInfo,
        interface: u8,
        timeout: Timeout,
    ) -> Result<Box<dyn BulkTransport>, TransportError>;

    /// Opens a HID interface.
    fn open_hid(
        &mut self,
        info: &DeviceInfo,
        timeout: Timeout,
    ) -> Result<Box<dyn HidTransport>, TransportError>;

    /// Opens a serial port with `settings` already applied.
    fn open_serial(
        &mut self,
        info: &DeviceInfo,
        settings: &SerialSettings,
        timeout: Timeout,
    ) -> Result<Box<dyn SerialTransport>, TransportError>;

    /// Opens a mass storage device.
    fn open_scsi(
        &mut self,
        info: &DeviceInfo,
        timeout: Timeout,
    ) -> Result<Box<dyn ScsiTransport>, TransportError>;
}
