//! Drivers of the USB panels and the lifecycle they share.
//!
//! A [`PanelDriver`] takes fitted [`ip_frame::Frame`]s and speaks to the panel
//! through the traits of `ip-transport`; it never opens a USB or serial library.
//! [`run_panel`] drives it on a [`ip_transport::Clock`], so that every wait can
//! be tested, and [`PanelSet`] runs one thread per panel.

mod context;
mod driver;
mod error;
mod feed;
mod lifecycle;
mod pacing;
mod threads;

#[cfg(feature = "beada")]
pub mod beada;
#[cfg(any(feature = "lianli", feature = "turing-usb"))]
mod des_usb;
#[cfg(feature = "lianli")]
pub mod lianli;
#[cfg(feature = "turing-serial")]
pub mod turing_serial;
#[cfg(feature = "turing-usb")]
pub mod turing_usb;

pub use context::{ExitBudget, RunContext};
#[cfg(any(feature = "lianli", feature = "turing-usb"))]
pub use des_usb::{DesUsbDriver, DesUsbModel, SharedEncoder, UsbLinks};
pub use driver::{
    FramePlan, FramePreparer, PanelDescription, PanelDriver, PanelSession, RepeatPolicy,
    SharedPreparer,
};
pub use error::PanelError;
pub use feed::{PanelEvent, PanelFeed, PanelObserver, PanelSettings};
pub use lifecycle::{LifecyclePolicy, PanelJob, run_panel};
pub use pacing::{Cadence, FpsCounter};
pub use threads::{PanelSet, PanelThread};
