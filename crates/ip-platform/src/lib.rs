//! What InfoPanel asks of the system it runs on: the monitors and the choice of that of
//! a profile, the folders, one instance at a time, privileges, the state of the process.
//!
//! The rules are plain code, tried on Linux. Only the `cfg(windows)` modules call the
//! system, with `unsafe`. The Linux side does the least that lets the program run; it
//! lists no monitor yet.
//!
//! Order at startup: [`prepare_process`], [`claim`], then the first run of `ip-store`,
//! which must find a data folder that nothing has written to yet.

mod displays;
mod error;
mod folders;
mod instance;
mod monitor;
mod names;
mod placement;
mod privilege;
mod startup;

pub use displays::monitors;
pub use error::PlatformError;
pub use folders::AppFolders;
pub use instance::{ANSWER_WAIT, Answer, Claim, Instance, claim, claim_within, instance_name};
pub use monitor::{Monitor, Rect};
pub use names::{apply_friendly_names, from_wide, picker_order};
pub use placement::{
    Placement, assign, choose, current_entry, fill, monitor_at, pick, place, primary, remember,
};
pub use privilege::is_elevated;
pub use startup::prepare_process;
