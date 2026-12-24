//! `--list-devices`: the USB, HID, serial and SCSI devices with their driver, which is
//! what tells why a panel is not reached.

use std::io::Write;

use ip_transport::{DeviceEnumerator, DeviceInfo, SystemEnumerator, Timeout, TransportKind};

use crate::AppError;

const KINDS: [(TransportKind, &str); 4] = [
    (TransportKind::Bulk, "USB bulk"),
    (TransportKind::Hid, "HID"),
    (TransportKind::Serial, "Serial"),
    (TransportKind::Scsi, "SCSI"),
];

fn line(device: &DeviceInfo) -> String {
    let ids = device.usb_id.map_or_else(
        || "----:----".to_owned(),
        |id| format!("{:04x}:{:04x}", id.vendor, id.product),
    );
    let mut line = format!("  {ids}");
    let parts = [
        ("product", &device.product),
        ("maker", &device.manufacturer),
        ("driver", &device.driver),
        ("location", &device.location),
    ];
    for (name, value) in parts {
        if let Some(value) = value {
            line.push_str(&format!("  {name}={value}"));
        }
    }
    line.push_str(&format!(
        "  id={}  path={}",
        device.instance_id, device.path
    ));
    line
}

/// Writes to `out` the devices of every kind. The identifiers hold serial numbers.
pub fn list_devices(out: &mut dyn Write) -> Result<(), AppError> {
    let mut system = SystemEnumerator;
    for (kind, title) in KINDS {
        writeln!(out, "{title}:")?;
        match system.devices(kind, Timeout::MAX) {
            Ok(found) if found.is_empty() => writeln!(out, "  none")?,
            Ok(found) => {
                for device in &found {
                    writeln!(out, "{}", line(device))?;
                }
            }
            Err(error) => writeln!(out, "  cannot be listed: {error}")?,
        }
    }
    Ok(())
}
