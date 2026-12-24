//! The HWiNFO sensors of an imported profile: the rule is `ip_store::rebind_hwinfo`,
//! the readings it asks about are those of the sensor store.

use ip_model::DisplayItem;
use ip_sensors::{BlockKey, HwInfoKey, SensorId, Snapshot};
use ip_store::{HwInfoIds, HwInfoSensors, rebind_hwinfo};

/// The readings of one round, as `ip-store` asks for them.
struct Readings<'a>(&'a Snapshot);

impl HwInfoSensors for Readings<'_> {
    fn contains(&self, remote_index: i32, ids: HwInfoIds) -> bool {
        let wanted = HwInfoKey {
            remote: remote_index,
            id: ids.id,
            instance: ids.instance,
            entry: ids.entry_id,
        };
        self.0.get(&SensorId::HwInfo(wanted)).is_some()
    }

    fn find(&self, remote_index: i32, name: &str) -> Option<HwInfoIds> {
        self.0
            .block(&BlockKey::HwInfo(remote_index))
            .filter(|(_, reading)| &*reading.name == name)
            .find_map(|(id, _)| match id {
                SensorId::HwInfo(found) => Some(HwInfoIds {
                    id: found.id,
                    instance: found.instance,
                    entry_id: found.entry,
                }),
                _ => None,
            })
    }
}

/// Binds again, by name, the HWiNFO sensors of items saved on another computer, and
/// gives how many changed. To be called once this computer's sensors have been read.
pub fn rebind_imported(items: &mut [DisplayItem], readings: &Snapshot) -> usize {
    rebind_hwinfo(items, &Readings(readings))
}
