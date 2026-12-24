//! A LibreHardwareMonitor that is already open, read through its own web server.
//!
//! The tree of `http://<host>:<port>/data.json` carries `ISensor.Identifier` as `SensorId`,
//! so the sensors have the identifiers of the helper without rebuilding them. The format is
//! the one of `HttpServer.cs` at the commit of the 0.9.7-pre742 package (numbers in `Raw*`);
//! the formatted texts of 0.9.5 and 0.9.6 are read too. Both feed the same block of the
//! store, so only one of the two ways runs at a time.

mod address;
mod client;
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
