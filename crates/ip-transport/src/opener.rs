//! Opening a listed device. The drivers open, close and open again through this
//! trait and never touch a USB or serial library.

use crate::{
    BulkTransport, DeviceInfo, HidTransport, ScsiTransport, SerialSettings, SerialTransport,
    Timeout, TransportError,
};

/// Turns a [`DeviceInfo`] into a transport. Dropping the transport closes it.
/// A transport whose device was unplugged answers
/// [`TransportError::Disconnected`] for good: the driver opens a new one.
pub trait DeviceOpener: Send {
    /// Claims `interface` of a USB device and gives its bulk endpoints.
    ///
    /// It never sends `SET_CONFIGURATION` for the configuration already
    /// active, which resets the endpoints and left a panel deaf (Linux port,
    /// `UsbConfiguration.cs`). At most it selects configuration 1 when another
    /// one is active, and only when `interface` is 0: never on the DS339
    /// (interface 3), whose chip can drop off the bus. The C# sends nothing at
    /// all through WinUSB.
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
