//! The identity of an item while the program runs.

use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// Tells one item from the others, as the `Guid` the C# gives each item in memory: what
/// is remembered about it, such as the scale of a chart, follows it when it moves in the
/// list or is edited. It is not in the file, so reading a profile again gives new ones.
///
/// A copy keeps it; a copy that becomes a second item, as when duplicating, must be
/// given a new one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ItemId(u64);

impl ItemId {
    /// One no other item has.
    pub fn new() -> Self {
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

impl Default for ItemId {
    fn default() -> Self {
        Self::new()
    }
}
