//! The shared store of readings: producers replace blocks, consumers take snapshots.

use std::sync::{Arc, PoisonError, RwLock};

use crate::snapshot::Block;
use crate::{BlockKey, HwInfoKey, Reading, SensorId, Snapshot};

/// Thread safe store of the latest readings.
#[derive(Debug, Default)]
pub struct SensorStore {
    current: RwLock<Arc<Snapshot>>,
}

impl SensorStore {
    /// An empty store.
    pub fn new() -> Self {
        Self::default()
    }

    /// The readings as they are now. Take one per frame and read everything from it.
    pub fn snapshot(&self) -> Arc<Snapshot> {
        Arc::clone(&self.current.read().unwrap_or_else(PoisonError::into_inner))
    }

    /// Replaces a whole block, so that sensors that vanished are no longer found.
    pub fn publish(&self, key: BlockKey, entries: Vec<(SensorId, Reading)>) {
        let block = Arc::new(Block::new(entries));
        self.update(|snapshot| {
            snapshot.blocks.insert(key, block);
        });
    }

    /// Removes a block. Removing the local HWiNFO connection also removes the remote
    /// ones, which never work without it.
    pub fn remove(&self, key: &BlockKey) {
        self.update(|snapshot| {
            if *key == BlockKey::HwInfo(HwInfoKey::LOCAL) {
                snapshot
                    .blocks
                    .retain(|k, _| !matches!(k, BlockKey::HwInfo(_)));
            } else {
                snapshot.blocks.remove(key);
            }
        });
    }

    fn update(&self, change: impl FnOnce(&mut Snapshot)) {
        let mut current = self.current.write().unwrap_or_else(PoisonError::into_inner);
        // Copies the block list only if a reader still holds the previous snapshot.
        change(Arc::make_mut(&mut current));
    }
}
