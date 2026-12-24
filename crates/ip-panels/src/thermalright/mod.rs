//! The Thermalright panels: ChiZhu (87AD:70DB), LY (0416:5408), LY1
//! (0416:5409) and ALi (0416:5406) over USB bulk, Trofeo (0416:5302) over HID,
//! which moves its pictures to the bulk interface of the same device when there
//! is one, and the disks that answer as `USBLCD` over SCSI pass-through.
//!
//! Port of `InfoPanel/ThermalrightPanel/` and
//! `Services/ThermalrightPanelDeviceTask.cs`. Unlike it, a panel is chosen by
//! what was saved of it, no JPEG passes its limit, nothing is sent to a panel of
//! which no model is known and the search finds ALi. None sends anything at the
//! end. No panel here has been tried on hardware.

mod ali;
mod ali_link;
mod channel;
mod chizhu;
mod chizhu_link;
mod discovery;
mod driver;
mod family;
mod identity;
mod lookup;
mod ly;
mod ly_link;
mod ly_variant;
mod model;
mod opened;
mod options;
mod picture;
mod saved;
mod scsi;
mod scsi_link;
mod session;
mod table;
mod trofeo;
mod trofeo_link;
mod upgrade;

pub use crate::claims::Claims;
pub use ali::{ali_init, ali_message};
pub use chizhu::{chizhu_init, chizhu_packet};
pub use discovery::{ThermalrightLinks, discover};
pub use driver::{ThermalrightConfig, ThermalrightDriver};
pub use identity::{Identity, IdentitySlot};
pub use ly::{LyChip, ly_init, ly_message};
pub use model::{Pixels, Protocol, ThermalrightModel, Transport};
pub use options::PictureOptions;
pub use picture::{MAX_JPEG_BYTES, MAX_LY_JPEG_BYTES, MaskOverlays};
pub use saved::{misdriven, saved_names};
pub use scsi::{crc32, scsi_cdb};
pub use table::MODELS;
pub use trofeo::{trofeo_init, trofeo_message};

use ip_transport::UsbId;

/// Vendor and product of the ChiZhu panels: the model is only known by asking.
pub const CHIZHU_USB_ID: UsbId = UsbId::new(0x87ad, 0x70db);
/// Vendor and product of the Trofeo HID panels and of their bulk interface.
pub const TROFEO_USB_ID: UsbId = UsbId::new(0x0416, 0x5302);
/// Vendor and product of the LY panels; which of them is only known by asking.
pub const LY_USB_ID: UsbId = UsbId::new(0x0416, 0x5408);
/// Vendor and product of the LY1 panels.
pub const LY1_USB_ID: UsbId = UsbId::new(0x0416, 0x5409);
/// Vendor and product of the ALi panels, shared with one of the SCSI ones.
pub const ALI_USB_ID: UsbId = UsbId::new(0x0416, 0x5406);
