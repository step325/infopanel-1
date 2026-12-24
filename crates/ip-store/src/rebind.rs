//! The HWiNFO sensors of items that come from another computer, found again by name
//! (`SharedModel.ImportProfile`). This crate does not read sensors: whoever does calls
//! [`rebind_hwinfo`] with them.

use ip_model::{DisplayItem, SensorBinding, SensorType};

/// What names a HWiNFO reading, besides the computer it is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HwInfoIds {
    /// Sensor id (`Id`).
    pub id: u32,
    /// Sensor instance (`Instance`).
    pub instance: u32,
    /// Reading id (`EntryId`).
    pub entry_id: u32,
}

/// The HWiNFO readings of this computer and of the remote ones.
pub trait HwInfoSensors {
    /// Whether there is a reading with this key.
    fn contains(&self, remote_index: i32, key: HwInfoIds) -> bool;

    /// The first reading whose original name (`NameDefault`) is exactly `name`.
    fn find(&self, remote_index: i32, name: &str) -> Option<HwInfoIds>;
}

/// The sensor of an item; a table has none of HWiNFO.
fn binding_of(item: &mut DisplayItem) -> Option<&mut SensorBinding> {
    match item {
        DisplayItem::Sensor(it) => Some(&mut it.binding),
        DisplayItem::Graph(it) => Some(&mut it.binding),
        DisplayItem::Bar(it) => Some(&mut it.binding),
        DisplayItem::Donut(it) => Some(&mut it.binding),
        DisplayItem::Gauge(it) => Some(&mut it.binding),
        DisplayItem::SensorImage(it) => Some(&mut it.binding),
        DisplayItem::HttpImage(it) => Some(&mut it.binding),
        _ => None,
    }
}

/// Points a HWiNFO binding that leads nowhere to the reading of the same name.
fn rebind(binding: &mut SensorBinding, sensors: &impl HwInfoSensors) -> bool {
    if binding.sensor_type != SensorType::HwInfo {
        return false;
    }
    let remote_index = binding.hw_info_remote_index;
    let present = HwInfoIds {
        id: binding.id,
        instance: binding.instance,
        entry_id: binding.entry_id,
    };
    if sensors.contains(remote_index, present) {
        return false;
    }
    let Some(found) = sensors.find(remote_index, &binding.sensor_name) else {
        return false;
    };
    binding.id = found.id;
    binding.instance = found.instance;
    binding.entry_id = found.entry_id;
    true
}

/// Rebinds every item, groups included (the C# program leaves those out), and gives how
/// many changed. To be called once the sensors have been read: before that every one of
/// them looks absent and none can be found.
pub fn rebind_hwinfo(items: &mut [DisplayItem], sensors: &impl HwInfoSensors) -> usize {
    let mut changed = 0;
    for item in items {
        if let DisplayItem::Group(group) = item {
            changed += rebind_hwinfo(&mut group.items, sensors);
        } else if let Some(binding) = binding_of(item) {
            changed += usize::from(rebind(binding, sensors));
        }
    }
    changed
}
