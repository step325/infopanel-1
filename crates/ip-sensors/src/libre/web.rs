//! A LibreHardwareMonitor that is already open, read through its own web server.
//!
//! The tree of `http://<host>:<port>/data.json` carries `ISensor.Identifier` as `SensorId`,
//! so the sensors have the identifiers of the helper without rebuilding them. Three shapes
//! of `HttpServer.cs` are read: 0.9.5 and 0.9.6 (no `Version`, `Raw*` as formatted texts),
//! 0.9.7-pre742 (`Version`, numbers in `Raw*`) and the builds after commit 677a3a56, whose
//! data counters are in bytes and are converted back. Both ways feed the same block of the
//! store, so only one of them runs at a time.

mod address;
mod client;
mod data;
mod error;
mod kind;
mod number;
mod page;
mod poll;
mod service;
mod status;
mod tree;

pub use address::{DEFAULT_PORT, WebSource};
pub use error::WebError;
pub use page::WebPage;
pub use poll::WebTimings;
pub use service::WebService;
pub use status::{WebState, WebStatus};
