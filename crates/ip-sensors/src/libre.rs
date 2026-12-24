//! LibreHardwareMonitor, through the .NET helper `InfoPanel.Sensors.Libre` or, in [`web`],
//! through a copy of the program that is already open.
//!
//! The helper talks JSON, one message per line, on its standard streams
//! (`docs/rust-port/analisi/04-sensori.md`, 6.4). [`Session`] turns those lines into the
//! readings of the store and is pure; [`LibreService`] runs the process, restarts it a
//! limited number of times and stops it within a time limit. The sensor identifiers are
//! the ones LibreHardwareMonitor gives, which is what the profiles save.

mod backoff;
mod catalog;
mod command;
mod message;
mod pipe;
mod process;
mod service;
mod session;
mod status;
mod supervisor;
mod units;
pub mod web;
#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;

pub use backoff::{Backoff, RestartPolicy};
pub use catalog::{Catalog, LibreHardware, LibreSensor};
pub use command::{Command, LibreSettings, PROTOCOL, UPDATE_INTERVAL};
pub use process::{DOTNET_FOLDER, HELPER_FILE_NAME, HelperCommand};
pub use service::{LibreService, STOP_LIMIT, ServiceError, Timings};
pub use session::{Outcome, Session};
pub use status::{LibreState, LibreStatus};
pub use units::unit_for;
