//! Turing Smart Screen over bulk USB (vendor `1cbe`).
//!
//! The Windows program drives it with `LcdDriver.TuringSmartScreen`; the memory
//! commands of `TuringDevice.cs` are not ported.

mod models;

pub use models::MODELS;

use ip_transport::{DeviceEnumerator, DeviceInfo, TransportError};

use crate::des_usb::{self, Family};
use crate::{DesUsbDriver, DesUsbModel, PanelError, SharedEncoder, UsbLinks};

/// The driver of the screen saved as `saved_id` in the settings.
#[must_use]
pub fn driver(
    model: &'static DesUsbModel,
    saved_id: &str,
    links: UsbLinks,
    encoder: SharedEncoder,
) -> DesUsbDriver {
    DesUsbDriver::new(Family::TuringUsb, model, saved_id, links, encoder)
}

/// The connected screens of this family, with their models.
pub fn discover(
    enumerator: &mut dyn DeviceEnumerator,
) -> Result<Vec<(DeviceInfo, &'static DesUsbModel)>, TransportError> {
    des_usb::discover(enumerator, &MODELS)
}

/// The 512 bytes of one command; `time_ms` is the local time of day.
pub fn command_packet(command: u8, time_ms: u32, args: &[u8]) -> Result<[u8; 512], PanelError> {
    des_usb::command_packet(Family::TuringUsb, command, time_ms, args)
}
