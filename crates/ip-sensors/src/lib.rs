//! Sensor identities, readings, history and the HWiNFO shared memory parser.
//!
//! This crate is pure logic: nothing here talks to the operating system.

mod history;
pub mod hwinfo;
mod id;
mod reading;
mod relink;
mod snapshot;
mod store;

pub use history::{CAPACITY, DEFAULT_INTERVAL, History};
pub use id::{HwInfoKey, SensorId, SensorSource};
pub use reading::{Numbers, Reading, Value};
pub use relink::relink_hwinfo;
pub use snapshot::{BlockKey, Snapshot};
pub use store::SensorStore;
