//! What the charts remember from one frame to the next.

use std::collections::HashMap;
use std::time::Duration;

use ip_eval::ChartMotion;
use ip_model::ItemId;

/// The motion of every chart, filed under the identity of its item as the C# files it
/// under its `Guid`: it follows the item when the list changes.
#[derive(Default)]
pub(crate) struct ChartMemory {
    motions: HashMap<ItemId, ChartMotion>,
}

impl ChartMemory {
    pub(crate) fn motion(&mut self, item: ItemId) -> &mut ChartMotion {
        self.motions.entry(item).or_default()
    }

    /// Drops what has expired, so that items long gone take no room.
    pub(crate) fn forget(&mut self, now: Duration) {
        self.motions.retain(|_, motion| !motion.is_forgotten(now));
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use ip_eval::{ChartFrame, bar_value};
    use ip_model::{BarItem, ItemId};
    use ip_sensors::{History, Snapshot};

    use super::ChartMemory;

    #[test]
    fn an_item_no_longer_drawn_is_dropped_when_its_value_expires() {
        let (snapshot, history) = (Snapshot::default(), History::new(Duration::MAX));
        let frame = ChartFrame {
            snapshot: &snapshot,
            history: &history,
            now: Duration::ZERO,
            frame_rate: 15,
            preview: true,
        };
        let mut memory = ChartMemory::default();
        let item = ItemId::new();
        bar_value(&BarItem::default(), &frame, memory.motion(item));
        memory.forget(Duration::from_secs(4));
        assert_eq!(memory.motions.len(), 1);
        memory.forget(Duration::from_secs(5));
        assert!(memory.motions.is_empty());
    }
}
