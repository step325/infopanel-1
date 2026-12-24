//! Drivers of the USB panels and the lifecycle they share.
//!
//! A [`PanelDriver`] takes fitted [`ip_frame::Frame`]s and speaks to the panel
//! through the traits of `ip-transport`; it never opens a USB or serial library.
//! [`run_panel`] drives it on a [`ip_transport::Clock`], so that every wait can
//! be tested, and [`PanelSet`] runs one thread per panel.

#[cfg(any(feature = "ms9132", feature = "thermalright", feature = "thermaltake"))]
mod claims;
mod context;
mod driver;
mod error;
mod feed;
mod lifecycle;
#[cfg(any(
    feature = "jpeg-serial",
    feature = "ms9132",
    feature = "thermalright",
    feature = "thermaltake",
    feature = "turing-serial"
))]
mod message;
mod pacing;
#[cfg(any(
    feature = "jpeg-serial",
    feature = "lianli",
    feature = "thermalright",
    feature = "thermaltake",
    feature = "turing-usb"
))]
mod prepared;
#[cfg(any(feature = "ms9132", feature = "thermalright"))]
mod siblings;
#[cfg(any(feature = "beada", feature = "jpeg-serial", feature = "ms9132"))]
mod slot;
mod threads;

#[cfg(feature = "beada")]
pub mod beada;
#[cfg(any(feature = "lianli", feature = "turing-usb"))]
mod des_usb;
#[cfg(feature = "jpeg-serial")]
pub mod jpeg_serial;
#[cfg(feature = "lianli")]
pub mod lianli;
#[cfg(feature = "ms9132")]
pub mod ms9132;
#[cfg(feature = "thermalright")]
pub mod thermalright;
#[cfg(feature = "thermaltake")]
pub mod thermaltake;
#[cfg(feature = "turing-serial")]
pub mod turing_serial;
#[cfg(feature = "turing-usb")]
pub mod turing_usb;

#[cfg(any(feature = "ms9132", feature = "thermalright", feature = "thermaltake"))]
pub use claims::Claims;
pub use context::{ExitBudget, RunContext};
#[cfg(any(feature = "lianli", feature = "turing-usb"))]
pub use des_usb::{DesUsbDriver, DesUsbModel, UsbLinks};
pub use driver::{
    FramePlan, FramePreparer, PanelDescription, PanelDriver, PanelSession, RepeatPolicy,
    SharedPreparer,
};
pub use error::PanelError;
pub use feed::{PanelEvent, PanelFeed, PanelObserver, PanelSettings};
pub use lifecycle::{LifecyclePolicy, PanelJob, run_panel};
pub use pacing::{Cadence, FpsCounter};
#[cfg(any(
    feature = "jpeg-serial",
    feature = "lianli",
    feature = "thermalright",
    feature = "thermaltake",
    feature = "turing-usb"
))]
pub use prepared::SharedEncoder;
#[cfg(any(feature = "beada", feature = "jpeg-serial", feature = "ms9132"))]
pub use slot::Slot;
pub use threads::{PanelSet, PanelThread};
