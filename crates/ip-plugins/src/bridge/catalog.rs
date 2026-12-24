//! The tree of the plugin sensors: plugin, container, entry, with the names to show and the
//! ids a profile saves (`PluginSensors.xaml.cs:95-121`).

use std::sync::Arc;

use ip_sensors::SensorId;

/// A loaded plugin and what it offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginSensors {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// The containers that have entries, in the order of the host.
    pub containers: Vec<SensorContainer>,
}

/// A group of entries of a plugin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SensorContainer {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its entries, in the order of the host.
    pub entries: Vec<SensorEntry>,
}

/// One entry: what a display item can be bound to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SensorEntry {
    /// Its name.
    pub name: Arc<str>,
    /// Where its reading is in the store.
    pub id: SensorId,
}
