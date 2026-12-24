//! The logic of the InfoPanel editor without any interface: a session over the items of
//! one profile, with selection, changes, groups, undo and redo, clipboard, search,
//! explicit save and the automatic copy.
//!
//! The interface turns its events into calls on [`EditSession`] and draws what
//! [`EditSession::nodes`] and [`EditSession::items`] give. Time is never read here: the
//! calls that depend on it receive it.
//!
//! The behaviour is that of the Windows program, except for its listed defects: see
//! `docs/rust-port/analisi/10-interfaccia-editor-finestre.md`, section 3.18.

mod add;
mod arrows;
mod autosave;
mod canvas;
mod change;
mod clipboard;
mod creation;
mod drop;
mod duplicate;
mod error;
mod group;
mod history;
mod item;
mod node;
mod order;
mod persist;
mod remove;
mod search;
mod selection;
mod sensor;
mod session;
mod tree;

pub use arrows::{Arrow, MoveStep};
pub use autosave::{AutosaveRules, AutosaveState};
pub use canvas::Bounds;
pub use clipboard::Clipping;
pub use creation::{NewItem, SensorShape};
pub use drop::DropAt;
pub use error::EditorError;
pub use item::{base_mut, kind};
pub use node::{ItemId, Node};
pub use order::{ListEnd, ListStep};
pub use persist::Opened;
pub use sensor::{SensorKey, SensorPick};
pub use session::EditSession;
