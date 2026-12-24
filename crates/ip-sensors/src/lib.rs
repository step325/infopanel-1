//! Sensor identities, readings, history, the HWiNFO shared memory reader, the
//! LibreHardwareMonitor helper and the detection of the PawnIO driver.
//!
//! All of it is pure logic or plain process handling except what calls Windows, which lives
//! in `cfg(windows)` modules, the only places where `unsafe` is allowed.

mod history;
pub mod hwinfo;
mod id;
pub mod libre;
pub mod pawnio;
mod reading;
mod snapshot;
mod store;
mod table;

pub use history::{CAPACITY, DEFAULT_INTERVAL, History};
pub use id::{HwInfoKey, SensorId, SensorSource};
pub use reading::{Numbers, Reading, Value};
pub use snapshot::{BlockKey, Snapshot};
pub use store::SensorStore;
pub use table::{Cell, Table};
