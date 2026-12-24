//! The logic of the InfoPanel editor without any interface: a session over the items of
//! one profile, with selection, changes, groups, undo and redo, clipboard, search,
//! explicit save and the automatic copy; the gestures of the pointer and the keyboard;
//! the trees of sensors; the rule of the profiles bound to a program.
//!
//! The interface turns its events into calls on [`Pointer`] and [`EditSession`] and
//! draws what [`EditSession::nodes`], [`EditSession::items`] and
//! [`EditSession::handles`] give. Time is never read here: the calls that depend on it
//! receive it.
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
mod drag;
mod drop;
mod duplicate;
mod error;
mod geometry;
mod group;
mod history;
mod hit;
mod item;
mod keyboard;
mod node;
mod order;
mod persist;
mod pointer;
mod programs;
mod remove;
mod resize;
mod search;
mod selection;
mod sensor;
mod sensor_tree;
mod session;
mod snap;
mod tree;

pub use arrows::{Arrow, MoveStep};
pub use autosave::{AutosaveJob, AutosaveRules, AutosaveState, CopyOffered};
pub use clipboard::Clipping;
pub use creation::{NewItem, SensorShape};
pub use drop::DropAt;
pub use error::EditorError;
pub use geometry::{Bounds, Measure, Point, contains};
pub use item::{base_mut, kind, same_value};
pub use keyboard::EditKey;
pub use node::{ItemId, Node};
pub use order::{ListEnd, ListStep};
pub use persist::Opened;
pub use pointer::{Button, Modifiers, Pointer, Pressed, Stage, Surface};
pub use programs::{ProgramRules, visible_profiles};
pub use resize::Handle;
pub use sensor::{SensorKey, SensorPick};
pub use sensor_tree::{
    HwInfoRow, PluginRow, SensorLeaf, TreeContent, TreeKey, TreeNode, choose_connection,
    filter_tree, hwinfo_rows, hwinfo_tree, libre_tree, plugin_tree,
};
pub use session::EditSession;
