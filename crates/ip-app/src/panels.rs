//! The USB panels: which run, what they are fed and what they say, where the C#
//! has one task for each family (`Services/*PanelTask.cs`).
//!
//! Each running panel has two threads, as in the original: one speaks to it
//! (`ip_panels::run_panel`) and one fits the frames of its profile, with a single
//! place between them for the last picture made.

mod artist;
mod board;
mod brake;
mod build;
mod feed;
mod hardware;
mod links;
mod masks;
mod models;
mod observer;
mod search;
mod spec;
mod supervisor;
mod thread;
mod time;
mod told;
mod wanted;

pub(crate) use brake::Brake;
pub use hardware::{Hardware, SystemHardware};
pub(crate) use models::model_info;
pub(crate) use search::Found;
pub(crate) use supervisor::{Panels, SUSPEND_LIMIT};
pub(crate) use wanted::entries;
