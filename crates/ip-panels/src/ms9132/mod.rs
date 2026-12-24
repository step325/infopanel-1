//! The MacroSilicon MS9132 bridge (345F:9132), behind the Jonsbo DS339 and the
//! VMAX 4.6": one engine, the two differing by the tables of their sequences
//! (`JonsboPanel/JonsboMs9132Device.cs`, `VmaxPanel/VmaxUsbDevice.cs` and their
//! device tasks).
//!
//! Commands are feature reports on the HID interface; pictures are raw pixels
//! on the bulk endpoint of interface 3.

mod bridges;
mod candidate;
mod choice;
mod control;
mod discovery;
mod driver;
mod edid;
mod handles;
mod mode;
mod model;
mod opening;
mod picture;
mod probe;
mod session;
mod startup;
mod tables;
mod video;

use ip_transport::UsbId;

pub use discovery::{Ms9132Found, Ms9132Links, discover};
pub use driver::{Ms9132Config, Ms9132Driver};
pub use edid::{EdidFamily, EdidInfo, family, parse_edid};
pub use handles::{Ms9132Identity, ScreenSwitch};
pub use mode::{Mode, choose_mode, vic_for};
pub use model::{Ms9132Kind, Ms9132Pixels, Ms9132Startup, Ms9132Variant};

/// VID and PID of the bridge, the same for both panels.
pub const MS9132_USB_ID: UsbId = UsbId::new(0x345f, 0x9132);

/// The "msusb video" interface.
const VIDEO_INTERFACE: u8 = 3;
/// Its bulk OUT endpoint.
const VIDEO_ENDPOINT: u8 = 0x04;
