//! The web server built into InfoPanel: the list of the profiles, a page that shows one
//! of them and keeps it up to date, and its picture as PNG or JPEG.
//!
//! | Path | Answer |
//! |---|---|
//! | `/` | every profile, with its name and size |
//! | `/{position}` | the page that reloads the picture |
//! | `/{position}/image` | PNG; with `?format=jpg`, JPEG |
//!
//! Nothing is drawn here: the profiles and their latest frames come from a
//! [`PanelSource`], the JPEG encoder from whoever starts the [`Server`], and no path
//! reads a file of the disk. The server listens on the one address of the settings and
//! has no authentication, like the original (`Services/WebServerTask.cs`).

mod accept;
mod cache;
mod connection;
mod error;
mod limits;
mod listen;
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
pub use server::{Server, StopOutcome};
pub use source::{PanelSource, ProfileSummary};
