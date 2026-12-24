//! An immutable view of every reading, as it was at one moment.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use crate::{HwInfoKey, Reading, SensorId};

/// A part of the store that one producer replaces as a whole.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum BlockKey {
    /// One HWiNFO connection, by remote index.
    HwInfo(i32),
    /// LibreHardwareMonitor.
    Libre,
    /// One plugin, by plugin id.
    Plugin(Arc<str>),
    /// Linux hwmon.
    Hwmon,
}

/// The readings of one block, in the order the producer gave them.
#[derive(Debug, Default)]
pub(crate) struct Block {
    entries: Vec<(SensorId, Reading)>,
    index: HashMap<SensorId, usize>,
}

impl Block {
    /// Like the C# dictionaries: a repeated id keeps its place and takes the last reading.
    pub(crate) fn new(entries: Vec<(SensorId, Reading)>) -> Self {
        let mut block = Self::default();
        for (id, reading) in entries {
            if let Some(&at) = block.index.get(&id) {
                block.entries[at].1 = reading;
            } else {
                block.index.insert(id.clone(), block.entries.len());
                block.entries.push((id, reading));
            }
        }
        block
    }

    fn get(&self, id: &SensorId) -> Option<&Reading> {
        self.index.get(id).map(|&at| &self.entries[at].1)
    }
}

/// Every reading at one moment. It never changes, so a frame drawn from it is coherent.
#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    pub(crate) blocks: BTreeMap<BlockKey, Arc<Block>>,
}

impl Snapshot {
    /// The reading of a sensor, or `None` if nobody publishes it.
    pub fn get(&self, id: &SensorId) -> Option<&Reading> {
        self.blocks.values().find_map(|block| block.get(id))
    }

    /// The readings of one block, in the order the producer gave them.
    pub fn block(&self, key: &BlockKey) -> impl Iterator<Item = (&SensorId, &Reading)> {
        self.blocks
            .get(key)
            .into_iter()
            .flat_map(|block| block.entries.iter().map(|(id, reading)| (id, reading)))
    }

    /// True while the local HWiNFO connection is published.
    pub fn hwinfo_available(&self) -> bool {
        self.blocks
            .contains_key(&BlockKey::HwInfo(HwInfoKey::LOCAL))
    }
}
