//! The web server built into InfoPanel: the list of the profiles, a page that shows one
//! of them and keeps it up to date, and its picture as PNG or JPEG.
//!
//! | Path | Answer |
//! |---|---|
//! | `/` | every profile, with its name and size |
//! | `/{position}` | the page that reloads the picture |
//! | `/{position}/image` | PNG; with `?format=jpg`, JPEG |
//!
//! A request is answered only if its `Host` is an IP address, `localhost` or one of
//! [`ServerOptions::allowed_hosts`], so that a web page cannot read the panel by
//! making a name of its own resolve to this computer. A target in absolute form must
//! name that same `Host`.
//!
//! Nothing is drawn here: the profiles and their latest frames come from a
//! [`PanelSource`], the JPEG encoder from whoever starts the [`Server`], and no path
//! reads a file of the disk. The server listens on the one address of the settings and
//! has no authentication, like the original (`Services/WebServerTask.cs`).

mod accept;
mod cache;
mod connection;
mod error;
mod host;
mod limits;
mod listen;
mod options;
mod pages;
mod picture;
mod registry;
mod request;
mod response;
mod route;
mod server;
mod site;
mod source;

pub use error::WebError;
pub use limits::Limits;
pub use options::ServerOptions;
pub use server::{Server, StopOutcome};
pub use source::{PanelSource, ProfileSummary};
