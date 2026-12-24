//! How a found panel is written in the settings, and which connected ones have
//! a driver that does not let them be driven (`ThermalrightPanelHelper.cs`).

use ip_transport::{DeviceInfo, Timeout, TransportError, TransportKind};

use super::discovery::{disk_id, is_ali, is_bulk_of};
use super::{CHIZHU_USB_ID, LY_USB_ID, LY1_USB_ID, TROFEO_USB_ID, ThermalrightLinks};

const LIST_TIMEOUT: Timeout = Timeout::from_millis(2000);
/// The only driver these panels are reached through.
const WANTED: &str = "WinUSB";

/// The `DeviceId` and `DeviceLocation` the C# saves for a device of
/// [`super::discover`]: an identifier made from vendor and product for HID and
/// from the SCSI names for a disk, with the path as their place; the identifier
/// and the position of the system for a bulk device.
#[must_use]
pub fn saved_names(device: &DeviceInfo) -> (String, String) {
    let id = match device.kind {
        TransportKind::Hid => {
            let usb_id = device.usb_id.unwrap_or(TROFEO_USB_ID);
            let (vendor, product) = (usb_id.vendor, usb_id.product);
            format!(r"HID\VID_{vendor:04X}&PID_{product:04X}")
        }
        TransportKind::Scsi => disk_id(device),
        TransportKind::Bulk | TransportKind::Serial => {
            let location = device.location.clone().unwrap_or_default();
            return (device.instance_id.clone(), location);
        }
    };
    (id, device.path.clone())
}

fn is_panel(device: &DeviceInfo) -> bool {
    let named = [CHIZHU_USB_ID, LY_USB_ID, LY1_USB_ID];
    named.iter().any(|&id| is_bulk_of(device, id)) || is_ali(device)
}

/// The connected bulk panels whose driver is not `WinUSB`, each with the driver
/// it has, `none` for none: those another raw USB driver serves, which the C#
/// tells too (`CheckDriverService`), and those no driver lets a program reach,
/// which it does not see. Only the system of Windows names drivers this way:
/// elsewhere the answer is meaningless.
pub fn misdriven(
    links: &mut ThermalrightLinks,
) -> Result<Vec<(DeviceInfo, String)>, TransportError> {
    let mut found = links.listed(TransportKind::Bulk, |d| {
        // A driver the system does not name cannot be judged.
        is_panel(d) && d.driver.is_some()
    })?;
    let bare = links.enumerator.without_usb_driver(LIST_TIMEOUT)?;
    found.extend(bare.into_iter().filter(is_panel));
    let wrong = found.into_iter().filter_map(|device| {
        let driver = device.driver.clone().unwrap_or_else(|| "none".to_owned());
        (!driver.eq_ignore_ascii_case(WANTED)).then_some((device, driver))
    });
    Ok(wrong.collect())
}
