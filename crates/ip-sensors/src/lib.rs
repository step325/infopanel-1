//! Sensor identities, readings, history and the HWiNFO shared memory reader.
//!
//! All of it is pure logic except the opening of the shared memory on Windows, which lives
//! in a `cfg(windows)` module, the only place where `unsafe` is allowed.

mod history;
pub mod hwinfo;
mod id;
mod reading;
mod relink;
mod snapshot;
mod store;
mod table;

pub use history::{CAPACITY, DEFAULT_INTERVAL, History};
pub use id::{HwInfoKey, SensorId, SensorSource};
pub use reading::{Numbers, Reading, Value};
pub use relink::relink_hwinfo;
pub use snapshot::{BlockKey, Snapshot};
pub use store::SensorStore;
pub use table::{Cell, Table};
