//! The Thermalright panels, first part: ChiZhu (87AD:70DB) over USB bulk, and
//! Trofeo (0416:5302) over HID, which moves its pictures to the bulk interface
//! of the same device when there is one. The LY, LY1, ALi and SCSI models are
//! in the table and not driven yet.
//!
//! Port of `InfoPanel/ThermalrightPanel/` and
//! `Services/ThermalrightPanelDeviceTask.cs`. Unlike it, a panel is chosen by
//! what was saved of it, no JPEG passes [`MAX_JPEG_BYTES`] and nothing is sent
//! to a panel of which no model is known. Neither sends anything at the end.

mod channel;
mod chizhu;
mod chizhu_link;
mod claims;
mod discovery;
mod driver;
mod identity;
mod lookup;
mod model;
mod picture;
mod session;
mod table;
mod trofeo;
mod trofeo_link;
mod upgrade;

pub use chizhu::{chizhu_init, chizhu_packet};
pub use claims::Claims;
pub use discovery::{ThermalrightLinks, discover};
pub use driver::{ThermalrightConfig, ThermalrightDriver};
pub use identity::{Identity, IdentitySlot};
pub use model::{Pixels, Protocol, ThermalrightModel, Transport};
pub use picture::{MAX_JPEG_BYTES, MaskOverlays};
pub use table::MODELS;
pub use trofeo::{trofeo_init, trofeo_message};

use ip_transport::UsbId;

/// Vendor and product of the ChiZhu panels: the model is only known by asking.
pub const CHIZHU_USB_ID: UsbId = UsbId::new(0x87ad, 0x70db);
/// Vendor and product of the Trofeo HID panels and of their bulk interface.
pub const TROFEO_USB_ID: UsbId = UsbId::new(0x0416, 0x5302);
