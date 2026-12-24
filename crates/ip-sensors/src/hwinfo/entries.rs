//! From the raw blocks to readings with their identity.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use super::{Layout, ReadingBlock};
use crate::{HwInfoKey, Numbers, Reading, SensorId, Value};

impl Layout {
    /// The readings of connection `remote`, in HWiNFO order, ready to be published.
    ///
    /// A reading whose group does not exist is skipped. Two readings with the same key
    /// make one entry, with the name and unit of the first and the values of the last.
    ///
    /// Deviation from C#: `HWHash.FormatSensor` keeps the name, unit and type of the
    /// first read for as long as the connection lives, and refreshes only the values. Here
    /// they are those of this copy, so a unit changed in HWiNFO (°C to °F) never labels a
    /// value with the old one.
    pub fn entries(&self, remote: i32) -> Vec<(SensorId, Reading)> {
        let mut entries: Vec<(SensorId, Reading)> = Vec::new();
        let mut seen: HashMap<HwInfoKey, usize> = HashMap::new();
        for block in &self.readings {
            let Some(group) = self.sensors.get(block.sensor_index as usize) else {
                continue;
            };
            let key = HwInfoKey {
                remote,
                id: group.id,
                instance: group.instance,
                entry: block.id,
            };
            match seen.entry(key) {
                Entry::Occupied(at) => entries[*at.get()].1.value = value(block),
                Entry::Vacant(slot) => {
                    slot.insert(entries.len());
                    entries.push((SensorId::HwInfo(key), reading(block)));
                }
            }
        }
        entries
    }
}

fn value(block: &ReadingBlock) -> Value {
    Value::Number(Numbers {
        now: block.value,
        min: block.min,
        max: block.max,
        average: Some(block.average),
    })
}

fn reading(block: &ReadingBlock) -> Reading {
    Reading {
        name: block.name_default.clone(),
        kind: block.kind.name().into(),
        unit: block.unit.clone(),
        value: value(block),
    }
}
