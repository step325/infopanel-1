//! The BeadaPanel family: `StatusLink` commands on endpoint `0x02`, `PanelLink`
//! tags and raw RGB565 pictures on endpoint `0x01`.
//!
//! Port of `InfoPanel/BeadaPanel/` and `Services/BeadaPanelDeviceTask.cs`.

mod backlight;
mod checksum;
mod discovery;
mod driver;
mod info;
mod matching;
mod model;
mod panel_link;
mod query;
mod session;
mod status_link;

pub use backlight::backlight_level;
pub use discovery::{BeadaLinks, ProbeCache, discover};
pub use driver::BeadaDriver;
pub use info::{BeadaPanelInfo, parse_panel_info};
pub use matching::matches_saved;
pub use model::{BeadaModel, MODELS};
pub use panel_link::{PanelLinkKind, format_string, panel_link};
pub use status_link::{StatusLinkKind, status_link};

/// Vendor and product of every BeadaPanel: the model is only known by asking.
pub const USB_ID: ip_transport::UsbId = ip_transport::UsbId::new(0x4e58, 0x1001);

/// Commands to the panel (`StatusLink`).
const STATUS_OUT: ip_transport::OutEndpoint = ip_transport::OutEndpoint::new(0x02);
/// Answers to the commands.
const STATUS_IN: ip_transport::InEndpoint = ip_transport::InEndpoint::new(0x82);
/// Tags and pictures (`PanelLink`).
const LINK_OUT: ip_transport::OutEndpoint = ip_transport::OutEndpoint::new(0x01);
/// Where firmware 7 and later pushes its status by itself (Linux port).
const PUSH_IN: ip_transport::InEndpoint = ip_transport::InEndpoint::new(0x81);
