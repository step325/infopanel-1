//! The short form of a list of items, the same as `tools/oracle/editor/Trees.cs`, and
//! temporary folders.
// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(dead_code, unused_imports, clippy::unwrap_used, clippy::panic)]

mod build;
mod folder;
pub mod saved;

pub use build::{dump, id, item, items, named, profile, select, session, tree};
pub use folder::TempDir;
