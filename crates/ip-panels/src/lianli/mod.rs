//! Lian Li screens: command and picture in one transfer, flow control, and a
//! hard limit on the size of a picture.
//!
//! Port of `InfoPanel/LianLiPanel/` and `Services/LianLiPanelDeviceTask.cs`.

mod models;

pub use models::MODELS;

use ip_transport::{DeviceEnumerator, DeviceInfo, TransportError};

use crate::des_usb::{self, Family};
use crate::{DesUsbDriver, DesUsbModel, PanelError, SharedEncoder, UsbLinks};

/// The driver of the screen saved as `saved_id` in the settings. `frame_rate`
/// is its `TargetFrameRate`, told to the screen at the start only.
#[must_use]
pub fn driver(
    model: &'static DesUsbModel,
    saved_id: &str,
    frame_rate: u32,
    links: UsbLinks,
    encoder: SharedEncoder,
) -> DesUsbDriver {
    DesUsbDriver::new(Family::LianLi, model, saved_id, links, encoder).with_frame_rate(frame_rate)
}

/// The connected screens of this family, with their models.
pub fn discover(
    enumerator: &mut dyn DeviceEnumerator,
) -> Result<Vec<(DeviceInfo, &'static DesUsbModel)>, TransportError> {
    des_usb::discover(enumerator, &MODELS)
}

/// The 512 bytes of one command; `time_ms` is the counter of
/// `LianLiUsbScreenDevice.PrepareCommandHeader`.
pub fn command_packet(command: u8, time_ms: u32, args: &[u8]) -> Result<[u8; 512], PanelError> {
    des_usb::command_packet(Family::LianLi, command, time_ms, args)
}
