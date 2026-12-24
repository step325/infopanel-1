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

pub use context::{ExitBudget, RunContext};
pub use driver::{FramePlan, PanelDescription, PanelDriver, PanelSession, RepeatPolicy};
pub use error::PanelError;
pub use feed::{PanelEvent, PanelFeed, PanelObserver, PanelSettings};
pub use lifecycle::{LifecyclePolicy, PanelJob, run_panel};
pub use pacing::{Cadence, FpsCounter};
pub use threads::{PanelSet, PanelThread};
