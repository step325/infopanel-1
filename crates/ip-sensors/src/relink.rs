//! Reconnecting an HWiNFO sensor by name, as done when a profile is imported.

use crate::{BlockKey, HwInfoKey, SensorId, Snapshot};

/// The new key for a saved sensor whose key no longer exists: the first reading of the
/// same connection, in HWiNFO order, whose original name equals `sensor_name`.
///
/// `None` when the key still exists or no name matches: the saved key stays.
pub fn relink_hwinfo(snapshot: &Snapshot, key: HwInfoKey, sensor_name: &str) -> Option<HwInfoKey> {
    if snapshot.get(&SensorId::HwInfo(key)).is_some() {
        return None;
    }
    snapshot
        .block(&BlockKey::HwInfo(key.remote))
        .filter(|(_, reading)| &*reading.name == sensor_name)
        .find_map(|(id, _)| match id {
            SensorId::HwInfo(found) => Some(*found),
            _ => None,
        })
}
