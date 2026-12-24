//! The data of the plugins in the sensor store, under the ids the profiles saved
//! (`PluginProcessManager.cs:305-364`, `PluginHostConnection.cs:310-410`).
//!
//! A plugin is one block of the store. Names of entries only travel with the list of
//! plugins, at each load; units and the names inside tables also travel with the values and
//! are taken from there, where the original keeps those of the first load.

mod block;
mod catalog;
mod convert;

use std::collections::BTreeMap;
use std::sync::Arc;

use ip_sensors::{BlockKey, SensorStore};

use self::block::Block;
pub use self::catalog::{PluginSensors, SensorContainer, SensorEntry};
use crate::{Container, HostEvent, Notification, PluginMetadata, SensorBatch};

/// Publishes what the manager tells into a sensor store.
pub struct SensorBridge {
    store: Arc<SensorStore>,
    plugins: BTreeMap<String, Block>,
}

fn key_of(plugin_id: &str) -> BlockKey {
    BlockKey::Plugin(plugin_id.into())
}

impl SensorBridge {
    /// A bridge to `store`.
    pub fn new(store: Arc<SensorStore>) -> Self {
        Self {
            store,
            plugins: BTreeMap::new(),
        }
    }

    /// The loaded plugins that have entries, with their containers, by plugin id. The values
    /// are in the store.
    pub fn catalog(&self) -> Vec<PluginSensors> {
        let trees = self.plugins.iter().map(|(id, block)| block.tree(id));
        trees.filter(|tree| !tree.containers.is_empty()).collect()
    }

    /// Publishes and removes plugin readings as `event` says; other events change nothing.
    pub fn apply(&mut self, event: &HostEvent) {
        match event {
            HostEvent::Loaded {
                key,
                plugins,
                containers,
            } => self.load(key, plugins, containers),
            HostEvent::Unloaded { key, plugin_ids } => {
                self.drop_blocks(key, |id| plugin_ids.iter().any(|gone| gone == id));
            }
            HostEvent::Notification {
                key,
                notification: Notification::SensorUpdate(batches),
            } => self.update(key, batches),
            _ => {}
        }
    }

    fn load(
        &mut self,
        key: &str,
        plugins: &[PluginMetadata],
        containers: &BTreeMap<String, Vec<Container>>,
    ) {
        self.drop_blocks(key, |id| plugins.iter().all(|plugin| plugin.id != id));
        for plugin in plugins {
            let of_plugin = containers.get(&plugin.id).map_or(&[][..], Vec::as_slice);
            let block = Block::new(key, plugin, of_plugin);
            self.store.publish(key_of(&plugin.id), block.entries());
            self.plugins.insert(plugin.id.clone(), block);
        }
    }

    /// Removes the plugins of the host `key` that `gone` accepts. A plugin of the same id
    /// loaded since by another folder is not its own any more.
    fn drop_blocks(&mut self, key: &str, gone: impl Fn(&str) -> bool) {
        let store = &self.store;
        self.plugins.retain(|id, block| {
            let removed = block.owner() == key && gone(id);
            if removed {
                store.remove(&key_of(id));
            }
            !removed
        });
    }

    fn update(&mut self, key: &str, batches: &[SensorBatch]) {
        for batch in batches {
            let block = self.plugins.get_mut(&batch.plugin_id);
            let Some(block) = block.filter(|block| block.owner() == key) else {
                continue;
            };
            let mut changed = false;
            for update in &batch.updates {
                changed |= block.apply(update);
            }
            if changed {
                self.store
                    .publish(key_of(&batch.plugin_id), block.entries());
            }
        }
    }
}
