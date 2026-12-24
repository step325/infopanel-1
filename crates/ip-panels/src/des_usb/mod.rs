//! What Turing USB (`LcdDriver.TuringSmartScreen`, `TuringPanelUsbDeviceTask.cs`)
//! and Lian Li (`LianLiUsbScreenDevice.cs`, `LianLiPanelDeviceTask.cs`) share:
//! DES-CBC command packets of 512 bytes on bulk endpoint `0x01`, answers of 512
//! bytes on `0x81`, JPEG pictures, the same start and end of a session.

mod discovery;
mod driver;
mod family;
mod layers;
mod link;
mod model;
mod packet;
mod pictures;
mod session;
mod stamp;

pub(crate) use discovery::discover;
pub use driver::{DesUsbDriver, UsbLinks};
pub(crate) use family::Family;
pub use model::DesUsbModel;
pub(crate) use packet::command_packet;
pub use pictures::SharedEncoder;
