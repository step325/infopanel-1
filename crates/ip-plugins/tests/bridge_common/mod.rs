//! A bridge on an empty store, fed with the events of the manager as they travel.

#![allow(dead_code)] // each test binary uses its own part
#![allow(clippy::unwrap_used, clippy::panic)]

use std::sync::Arc;

use ip_plugins::{HostEvent, Notification, PluginMetadata, SensorBridge};
use ip_sensors::{BlockKey, Reading, SensorId, SensorStore, Value};
use serde_json::{Value as Json, json};

pub struct Rig {
    pub store: Arc<SensorStore>,
    pub bridge: SensorBridge,
}

pub fn rig() -> Rig {
    let store = Arc::new(SensorStore::new());
    let bridge = SensorBridge::new(store.clone());
    Rig { store, bridge }
}

impl Rig {
    /// `OnPluginsLoaded` of the host `key` with one plugin.
    pub fn load(&mut self, key: &str, plugin: &str, containers: Json) {
        let containers = json!({ plugin: containers });
        self.bridge.apply(&HostEvent::Loaded {
            key: key.to_owned(),
            plugins: vec![PluginMetadata {
                id: plugin.to_owned(),
                name: format!("{plugin} name"),
                ..PluginMetadata::default()
            }],
            containers: serde_json::from_value(containers).unwrap(),
        });
    }

    /// `OnSensorUpdate` of one plugin.
    pub fn update(&mut self, plugin: &str, updates: Json) {
        let batches = json!([{"PluginId": plugin, "Updates": updates}]);
        self.bridge.apply(&HostEvent::Notification {
            key: "k".to_owned(),
            notification: Notification::SensorUpdate(serde_json::from_value(batches).unwrap()),
        });
    }

    pub fn unload(&mut self, key: &str, plugin: &str) {
        self.bridge.apply(&HostEvent::Unloaded {
            key: key.to_owned(),
            plugin_ids: vec![plugin.to_owned()],
        });
    }

    pub fn reading(&self, path: &str) -> Option<Reading> {
        let id = SensorId::Plugin(path.into());
        self.store.snapshot().get(&id).cloned()
    }

    pub fn value(&self, path: &str) -> Value {
        self.reading(path).unwrap().value
    }

    /// The paths of a plugin, in the order of the store.
    pub fn paths(&self, plugin: &str) -> Vec<String> {
        let snapshot = self.store.snapshot();
        let key = BlockKey::Plugin(plugin.into());
        let block = snapshot.block(&key);
        block
            .map(|(id, _)| match id {
                SensorId::Plugin(path) => path.to_string(),
                other => panic!("{other:?}"),
            })
            .collect()
    }
}

pub fn sensor(id: &str, value: f64, unit: &str) -> Json {
    json!({"Id": id, "Name": format!("{id} name"), "Type": "sensor", "SensorValue": {
        "Value": value, "ValueMin": 1.0, "ValueMax": 90.0, "ValueAvg": 40.0, "Unit": unit}})
}

pub fn text(id: &str, value: &str) -> Json {
    json!({"Id": id, "Name": id, "Type": "text", "TextValue": value})
}

pub fn container(id: &str, ephemeral: bool, entries: Json) -> Json {
    json!({"Id": id, "Name": id, "IsEphemeralPath": ephemeral, "Entries": entries})
}

/// A table of one text column and one sensor column.
pub fn table(columns: [&str; 2], cpu: f64, unit: &str) -> Json {
    json!({"Columns": columns, "DefaultFormat": "0:200|1:60", "Rows": [[
        {"Type": "text", "TextValue": "a.exe"},
        {"Type": "sensor", "SensorName": "cpu", "SensorUnit": unit,
         "SensorValue": {"Value": cpu, "Unit": unit}},
    ]]})
}

pub fn update(container: &str, entry: &str, kind: &str, field: &str, value: Json) -> Json {
    json!({"ContainerId": container, "EntryId": entry, "Type": kind, field: value})
}
