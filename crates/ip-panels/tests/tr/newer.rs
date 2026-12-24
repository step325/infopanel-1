//! The benches of the LY, ALi and SCSI panels.

use std::sync::Arc;

use ip_frame::{AlphaType, Frame, PixelFormat};
use ip_panels::thermalright::Pixels;
use ip_transport::{DeviceInfo, TransportKind, UsbId};

use super::{Bench, bulk_info, endpoints, model, pattern};

pub const DISK: &str = r"SCSI\USBLCD_USB PRC System";
pub const DISK_PATH: &str = r"\\.\PhysicalDrive1";

/// A disk as the enumerator lists it.
pub fn scsi_disk(path: &str, vendor: &str, product: &str) -> DeviceInfo {
    let id = format!("{vendor}-{path}");
    let mut info = DeviceInfo::new(TransportKind::Scsi, &id, path);
    info.manufacturer = Some(vendor.to_owned());
    info.product = Some(product.to_owned());
    info
}

/// An RGBA frame that turns into `pattern` as RGB565 of this byte order.
pub fn raw_frame(width: u32, height: u32, pixels: Pixels) -> Arc<Frame> {
    let bytes = pattern((width * height * 2) as usize);
    let data: Vec<u8> = bytes
        .chunks(2)
        .flat_map(|pair| {
            let (high, low) = match pixels {
                Pixels::Rgb565BigEndian => (pair[0], pair[1]),
                _ => (pair[1], pair[0]),
            };
            let green = ((high & 0x07) << 5) | ((low >> 3) & 0x1c);
            [high & 0xf8, green, (low & 0x1f) << 3, 255]
        })
        .collect();
    let (format, alpha) = (PixelFormat::Rgba8888, AlphaType::Opaque);
    Arc::new(Frame::new(width, height, format, alpha, data).unwrap())
}

impl Bench {
    /// A bulk panel of the LY, LY1 or ALi chips, with its two endpoints.
    pub fn bulk(saved: &str) -> Self {
        let saved = model(saved);
        let (product, out) = match saved.enum_name {
            "TrofeoVision916LY1" => (0x5409, 0x02),
            "AliVision320x240" | "AliVision320x320" => (0x5406, 0x02),
            _ => (0x5408, 0x09),
        };
        let id = format!(r"USB\VID_0416&PID_{product:04X}\1");
        let info = bulk_info(&id, "usb-1", UsbId::new(0x0416, product));
        let bench = Self::listed(Some(saved), info);
        bench.panel.set_endpoints(endpoints(&[vec![0x81, out]]));
        bench
    }

    /// The disk of a SCSI panel.
    pub fn scsi() -> Self {
        let mut info = scsi_disk(DISK_PATH, "USBLCD", "USB PRC System");
        info.instance_id = DISK.to_owned();
        let bench = Self::listed(Some(model("EliteVisionScsi")), info);
        bench.panel.set_scsi_descriptor("USBLCD", "USB PRC System");
        bench
    }
}
