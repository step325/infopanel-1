//! Which devices are Thermalright panels, and which of them a saved one is.
//!
//! The C# opens the first HID device of the vendor and product
//! (`HidPanelDevice.cs:30-68`): with two panels alike that may be the other one.
//! It opens the saved disk number without looking at it (`TDT:453-456`).

use ip_transport::{
    DeviceEnumerator, DeviceInfo, DeviceOpener, Timeout, TransportError, TransportKind, UsbId,
};

use super::{ALI_USB_ID, CHIZHU_USB_ID, LY_USB_ID, LY1_USB_ID, TROFEO_USB_ID, ThermalrightModel};
use crate::PanelError;
use crate::claims::{Claim, Claims};

const LIST_TIMEOUT: Timeout = Timeout::from_millis(2000);
/// A Trofeo interface takes reports of 512 bytes (513 with their number).
const REPORT_LENGTH: usize = 512;
/// Drivers of mass storage: under one, 0416:5406 is a SCSI panel and not ALi.
const STORAGE_DRIVERS: [&str; 4] = ["USBSTOR", "UASPStor", "usb-storage", "uas"];

/// The system as a Thermalright driver sees it.
pub struct ThermalrightLinks {
    /// Lists the devices.
    pub enumerator: Box<dyn DeviceEnumerator>,
    /// Opens them.
    pub opener: Box<dyn DeviceOpener>,
    /// Shared by every Thermalright driver.
    pub claims: Claims,
}

pub(super) fn is_trofeo_hid(device: &DeviceInfo) -> bool {
    device.kind == TransportKind::Hid
        && device.usb_id == Some(TROFEO_USB_ID)
        && device
            .report_lengths
            .is_some_and(|lengths| lengths.output >= REPORT_LENGTH)
}

pub(super) fn is_bulk_of(device: &DeviceInfo, usb_id: UsbId) -> bool {
    device.kind == TransportKind::Bulk && device.usb_id == Some(usb_id)
}

/// The bulk device of this identifier, else none: identifiers tell two panels
/// apart, and the C# takes no other either.
pub(super) fn bulk_at(device: &DeviceInfo, usb_id: UsbId, saved_id: &str) -> bool {
    is_bulk_of(device, usb_id) && device.instance_id.eq_ignore_ascii_case(saved_id)
}

/// Whether a disk says `USBLCD` as its maker (`ScsiPanelDevice.cs:160`).
pub(super) fn is_usblcd_vendor(vendor: &str) -> bool {
    vendor.to_ascii_uppercase().contains("USBLCD")
}

pub(super) fn is_usblcd(device: &DeviceInfo) -> bool {
    let vendor = device.manufacturer.as_deref();
    device.kind == TransportKind::Scsi && vendor.is_some_and(is_usblcd_vendor)
}

/// The `DeviceId` the C# gives a disk.
pub(super) fn disk_id(device: &DeviceInfo) -> String {
    let part = |value: &Option<String>| value.clone().unwrap_or_default();
    let (vendor, product) = (part(&device.manufacturer), part(&device.product));
    format!(r"SCSI\{vendor}_{product}")
}

pub(super) fn is_ali(device: &DeviceInfo) -> bool {
    let storage = |driver: &String| {
        STORAGE_DRIVERS
            .iter()
            .any(|known| known.eq_ignore_ascii_case(driver))
    };
    is_bulk_of(device, ALI_USB_ID) && !device.driver.as_ref().is_some_and(storage)
}

impl ThermalrightLinks {
    pub(super) fn listed(
        &mut self,
        kind: TransportKind,
        wanted: impl Fn(&DeviceInfo) -> bool,
    ) -> Result<Vec<DeviceInfo>, TransportError> {
        let mut devices = self.enumerator.devices(kind, LIST_TIMEOUT)?;
        devices.retain(wanted);
        Ok(devices)
    }

    /// Takes the device at `at` of `found`, unless a session holds it.
    fn take(
        &mut self,
        mut found: Vec<DeviceInfo>,
        at: Option<usize>,
    ) -> Result<(DeviceInfo, Claim), PanelError> {
        let device = found.swap_remove(at.ok_or(PanelError::NotFound)?);
        let claim = self.claims.hold(&device.path).ok_or(PanelError::NotFound)?;
        Ok((device, claim))
    }

    /// The bulk panel of these identifiers saved as `saved_id`.
    pub(super) fn bulk(
        &mut self,
        usb_id: UsbId,
        saved_id: &str,
    ) -> Result<(DeviceInfo, Claim), PanelError> {
        let found = self.listed(TransportKind::Bulk, |d| bulk_at(d, usb_id, saved_id))?;
        let first = (!found.is_empty()).then_some(0);
        self.take(found, first)
    }

    /// The HID interface at the saved path, or the only free one. Also returns
    /// how many are connected.
    pub(super) fn trofeo(
        &mut self,
        saved_path: &str,
    ) -> Result<(DeviceInfo, usize, Claim), PanelError> {
        let found = self.listed(TransportKind::Hid, is_trofeo_hid)?;
        let connected = found.len();
        let path = |d: &DeviceInfo| d.path.clone();
        let at = self.claims.choose(&found, saved_path, path);
        let (device, claim) = self.take(found, at)?;
        Ok((device, connected, claim))
    }

    /// The disk at the saved path, or the only free one, among those of the
    /// saved kind.
    pub(super) fn disk(
        &mut self,
        saved_id: &str,
        saved_path: &str,
    ) -> Result<(DeviceInfo, Claim), PanelError> {
        let found = self.listed(TransportKind::Scsi, |d| {
            is_usblcd(d) && disk_id(d).eq_ignore_ascii_case(saved_id)
        })?;
        let path = |d: &DeviceInfo| d.path.clone();
        let at = self.claims.choose(&found, saved_path, path);
        self.take(found, at)
    }
}

/// Every connected panel, for the list shown to the user, with the model it
/// starts as: the one the answer to its opening may correct. That of a ChiZhu is
/// unknown until then, the probes of the C# (`HLP:295-493`) not being ported.
/// Disks that cannot be listed are left out, as in the C#.
pub fn discover(
    links: &mut ThermalrightLinks,
) -> Result<Vec<(DeviceInfo, Option<&'static ThermalrightModel>)>, TransportError> {
    let model = ThermalrightModel::from_enum_name;
    let bulk = links.listed(TransportKind::Bulk, |_| true)?;
    let trofeo = links.listed(TransportKind::Hid, is_trofeo_hid)?;
    let disks = links.listed(TransportKind::Scsi, is_usblcd);
    let mut found = Vec::new();
    let mut add = |devices: &[DeviceInfo], wanted: &dyn Fn(&DeviceInfo) -> bool, name| {
        let kept = devices.iter().filter(|device| wanted(device));
        found.extend(kept.map(|device| (device.clone(), model(name))));
    };
    add(&bulk, &|d| is_bulk_of(d, CHIZHU_USB_ID), "Unknown");
    add(&bulk, &|d| is_bulk_of(d, LY_USB_ID), "TrofeoVision916");
    add(&bulk, &|d| is_bulk_of(d, LY1_USB_ID), "TrofeoVision916LY1");
    add(&bulk, &is_ali, "AliVision320x320");
    add(&trofeo, &|_| true, "TrofeoVision");
    add(&disks.unwrap_or_default(), &|_| true, "EliteVisionScsi");
    Ok(found)
}
