//! Identity of a sensor, as saved in the profiles.

use std::sync::Arc;

/// Where a reading comes from. The variant names are the XML names of `SensorType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SensorSource {
    /// HWiNFO shared memory.
    HwInfo,
    /// LibreHardwareMonitor.
    Libre,
    /// A .NET plugin.
    Plugin,
    /// Linux hwmon; written by the C# Linux port.
    Hwmon,
}

/// The four numbers that identify an HWiNFO reading.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct HwInfoKey {
    /// Connection (`HwInfoRemoteIndex`): [`HwInfoKey::LOCAL`], or 1, 2, ... for remote PCs.
    pub remote: i32,
    /// `Id`: identifier of the sensor group.
    pub id: u32,
    /// `Instance`: instance of the sensor group.
    pub instance: u32,
    /// `EntryId`: identifier of the reading inside the group.
    pub entry: u32,
}

impl HwInfoKey {
    /// Connection index of the PC InfoPanel runs on.
    pub const LOCAL: i32 = -1;
}

/// Identity of a sensor in one of the four sources.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SensorId {
    /// An HWiNFO reading.
    HwInfo(HwInfoKey),
    /// `LibreSensorId`: the LibreHardwareMonitor identifier, unchanged.
    Libre(Arc<str>),
    /// `PluginSensorId`: the `/plugin/container/entry` path.
    Plugin(Arc<str>),
    /// Stable id of the Linux port, kept as text (saved in `LibreSensorId`).
    Hwmon(Arc<str>),
}

impl SensorId {
    /// The source this identity belongs to.
    pub fn source(&self) -> SensorSource {
        match self {
            Self::HwInfo(_) => SensorSource::HwInfo,
            Self::Libre(_) => SensorSource::Libre,
            Self::Plugin(_) => SensorSource::Plugin,
            Self::Hwmon(_) => SensorSource::Hwmon,
        }
    }
}
