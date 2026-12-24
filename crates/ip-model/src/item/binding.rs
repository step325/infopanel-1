//! The binding every item that shows a sensor has.

use super::slot::Slot;
use super::{SensorType, SensorValueType};

/// Which sensor an item shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SensorBinding {
    /// Current value, minimum, maximum or average. Written twice, as `_valueType` and
    /// `ValueType`.
    pub value_type: SensorValueType,
    /// Name of the sensor.
    pub sensor_name: String,
    /// Source of the sensor.
    pub sensor_type: SensorType,
    /// HWiNFO remote computer, -1 for this one.
    pub hw_info_remote_index: i32,
    /// HWiNFO sensor id.
    pub id: u32,
    /// HWiNFO sensor instance.
    pub instance: u32,
    /// HWiNFO reading id.
    pub entry_id: u32,
    /// LibreHardwareMonitor identifier.
    pub libre_sensor_id: String,
    /// Plugin sensor identifier.
    pub plugin_sensor_id: String,
}

impl Default for SensorBinding {
    fn default() -> Self {
        Self {
            value_type: SensorValueType::Now,
            sensor_name: String::new(),
            sensor_type: SensorType::HwInfo,
            hw_info_remote_index: -1,
            id: 0,
            instance: 0,
            entry_id: 0,
            libre_sensor_id: String::new(),
            plugin_sensor_id: String::new(),
        }
    }
}

impl SensorBinding {
    /// The elements up to the identifiers; the gauge puts `FlipX` after them.
    pub(crate) const NAMES: &'static [&'static str] = &[
        "_valueType",
        "SensorName",
        "SensorType",
        "HwInfoRemoteIndex",
        "Id",
        "Instance",
        "EntryId",
        "LibreSensorId",
        "PluginSensorId",
    ];
    /// The property behind `_valueType`.
    pub(crate) const VALUE_TYPE: &'static [&'static str] = &["ValueType"];

    pub(crate) fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        Some(match name {
            "_valueType" | "ValueType" => Slot::ValueType(&mut self.value_type),
            "SensorName" => Slot::Text(&mut self.sensor_name),
            "SensorType" => Slot::SensorType(&mut self.sensor_type),
            "HwInfoRemoteIndex" => Slot::Int(&mut self.hw_info_remote_index),
            "Id" => Slot::UInt(&mut self.id),
            "Instance" => Slot::UInt(&mut self.instance),
            "EntryId" => Slot::UInt(&mut self.entry_id),
            "LibreSensorId" => Slot::Text(&mut self.libre_sensor_id),
            "PluginSensorId" => Slot::Text(&mut self.plugin_sensor_id),
            _ => return None,
        })
    }
}
