//! The serial panels fed with JPEG: the Jonsbo DS916, which takes the bare file
//! (`JonsboPanel/JonsboSerialDevice.cs`), and the Jungle Leopard / Hongtai
//! ones, which take it in an envelope between commands
//! (`JlPanel/JlSerialDevice.cs`).
//!
//! Where `JL-PROTOCOL.md` and the code disagree, the code is followed.

mod command;
mod discovery;
mod driver;
mod greet;
mod identity;
mod info;
mod model;
mod picture;
mod port;
mod reply;
mod session;

pub use command::{jl_command, jl_envelope};
pub use discovery::{JpegSerialLinks, discover};
pub use driver::{JpegSerialConfig, JpegSerialDriver};
pub use identity::{Ds916Identity, JpegSerialIdentity, parse_ds916_identity};
pub use info::{JlInfo, parse_jl_info};
pub use model::{JL_OEM_PIDS, JpegSerialModel, is_port_of};
