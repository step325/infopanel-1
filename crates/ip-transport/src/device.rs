//! Identity of the devices and their enumeration.

use crate::{Timeout, TransportError};

/// USB vendor and product identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UsbId {
    /// Vendor identifier (VID).
    pub vendor: u16,
    /// Product identifier (PID).
    pub product: u16,
}

impl UsbId {
    /// A VID:PID pair.
    #[must_use]
    pub const fn new(vendor: u16, product: u16) -> Self {
        Self { vendor, product }
    }
}

/// The way a device is reached.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TransportKind {
    /// USB bulk endpoints (WinUSB, usbfs).
    Bulk,
    /// HID reports.
    Hid,
    /// Serial port.
    Serial,
    /// SCSI pass-through to a mass storage device.
    Scsi,
}

/// Sizes of the HID reports, in data bytes: the report number byte that the C#
/// (HidSharp) counts is left out.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReportLengths {
    /// Longest input report.
    pub input: usize,
    /// Longest output report.
    pub output: usize,
    /// Longest feature report.
    pub feature: usize,
}

/// One connected device, as found by a [`DeviceEnumerator`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceInfo {
    /// How the device is reached.
    pub kind: TransportKind,
    /// VID and PID, when the system knows them (not for SCSI disks).
    pub usb_id: Option<UsbId>,
    /// Identifier of the system (`PNPDeviceID`, `DeviceID`), compared with the
    /// saved one.
    pub instance_id: String,
    /// What to open: device path, COM name, `\\.\PhysicalDriveN`.
    pub path: String,
    /// Identifier of the physical USB device the entry belongs to, in the form
    /// the C# saves (`USB\VID_345F&PID_9132\<instance>`): the same for all its
    /// interfaces and HID collections, equal to `instance_id` for a device of
    /// one interface. None for what is on no USB device.
    pub parent_id: Option<String>,
    /// Physical position (`LocationInformation`): that of the device, the same
    /// for all its interfaces.
    pub location: Option<String>,
    /// USB serial number.
    pub serial_number: Option<String>,
    /// Manufacturer or SCSI vendor string.
    pub manufacturer: Option<String>,
    /// Product string.
    pub product: Option<String>,
    /// Driver bound to the device (`WinUSB` or another one).
    pub driver: Option<String>,
    /// Report sizes, for HID interfaces.
    pub report_lengths: Option<ReportLengths>,
}

impl DeviceInfo {
    /// An entry with the fields every device has; the others are empty.
    #[must_use]
    pub fn new(kind: TransportKind, instance_id: &str, path: &str) -> Self {
        Self {
            kind,
            usb_id: None,
            instance_id: instance_id.to_owned(),
            path: path.to_owned(),
            parent_id: None,
            location: None,
            serial_number: None,
            manufacturer: None,
            product: None,
            driver: None,
            report_lengths: None,
        }
    }
}

/// Lists the connected devices.
///
/// `Hid` lists what the driver of the system shows by itself. `Bulk` lists the
/// interfaces reachable over bulk: whether one without a usable driver is among
/// them depends on the system, so the absence of a bulk entry does not mean the
/// device is absent.
pub trait DeviceEnumerator: Send {
    /// The devices reached through `kind`, found within `timeout`.
    fn devices(
        &mut self,
        kind: TransportKind,
        timeout: Timeout,
    ) -> Result<Vec<DeviceInfo>, TransportError>;

    /// The USB devices connected that no program reaches over bulk, each with the
    /// driver it has, for a search to say that one needs another driver. They are
    /// in no [`DeviceEnumerator::devices`] list. Empty where the system does not
    /// tell, which is everywhere but on Windows.
    fn without_usb_driver(&mut self, _timeout: Timeout) -> Result<Vec<DeviceInfo>, TransportError> {
        Ok(Vec::new())
    }
}
