//! The identity of an item while the program runs.

use std::sync::atomic::{AtomicU64, Ordering};

use super::DisplayItem;

static NEXT: AtomicU64 = AtomicU64::new(0);

/// Tells one item from the others, as the `Guid` the C# gives each item in memory: what
/// is remembered about it, such as the scale of a chart, follows it when it moves in the
/// list or is edited. It is not in the file, so reading a profile again gives new ones.
///
/// A clone keeps it; a copy that becomes a second item, as when duplicating, is made
/// with [`DisplayItem::duplicate`].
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

impl DisplayItem {
    /// A second item with the properties of this one and identities of its own, the
    /// items of a group included. After a plain clone the two would share what is
    /// remembered about them, such as the animation of a chart.
    #[must_use]
    pub fn duplicate(&self) -> Self {
        let mut copy = self.clone();
        copy.renew_identity();
        copy
    }

    fn renew_identity(&mut self) {
        if let Some(base) = self.base_mut() {
            base.id = ItemId::new();
        }
        if let Self::Group(group) = self {
            group.items.iter_mut().for_each(Self::renew_identity);
        }
    }
}
