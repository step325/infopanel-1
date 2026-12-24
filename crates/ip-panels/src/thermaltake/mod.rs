//! The Thermaltake 6" (264A:2347) and ASRock Phantom Gaming 360 (26CE:0A10)
//! panels: text commands and JPEG pictures over HID reports of 1024 bytes.
//!
//! Port of `InfoPanel/ThermaltakePanel/` and
//! `Services/ThermaltakePanelDeviceTask.cs`. Unlike it, a panel is chosen by
//! what was saved of it and the goodbye has a limit of time. Brightness is
//! software only: the C# never sends the command of the panel. The ASRock Steel Legend (26CE:0A11) is only in the Linux
//! port, not verified on hardware, and is not ported.

mod command;
mod discovery;
mod driver;
mod model;
mod port;
mod session;

pub use crate::claims::Claims;
pub use command::{command_packet, jpeg_packets};
pub use discovery::{FoundThermaltake, ThermaltakeLinks, device_id, device_location, discover};
pub use driver::{ThermaltakeConfig, ThermaltakeDriver};
pub use model::{MODELS, ThermaltakeModel};
