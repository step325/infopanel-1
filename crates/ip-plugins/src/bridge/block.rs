//! The readings of one plugin and how an update finds them.

use std::collections::HashMap;
use std::sync::Arc;

use ip_sensors::{Reading, SensorId};

use super::convert;
use crate::{Container, EntryUpdate};

pub(super) struct Block {
    /// The plugin folder whose host has it.
    owner: String,
    entries: Vec<(SensorId, Reading)>,
    /// Container id and entry id to place in `entries`.
    places: HashMap<(String, String), usize>,
}

impl Block {
    /// The entries in the order of the host, which is `IndexOrder`. Of two with the same
    /// path the last is kept, and only its updates are seen (`SENSORHASH[id] = ...`).
    pub(super) fn new(owner: &str, plugin_id: &str, containers: &[Container]) -> Self {
        let mut block = Self {
            owner: owner.to_owned(),
            entries: Vec::new(),
            places: HashMap::new(),
        };
        let mut paths: HashMap<Arc<str>, usize> = HashMap::new();
        for container in containers {
            for entry in &container.entries {
                // `PluginProcessManager.cs:341-343`.
                let path: Arc<str> = if container.is_ephemeral_path {
                    format!("/{plugin_id}/{}", entry.id).into()
                } else {
                    format!("/{plugin_id}/{}/{}", container.id, entry.id).into()
                };
                let reading = convert::reading(entry);
                let id = SensorId::Plugin(path.clone());
                let place = *paths.entry(path).or_insert(block.entries.len());
                if place < block.entries.len() {
                    block.places.retain(|_, taken| *taken != place);
                    block.entries[place] = (id, reading);
                } else {
                    block.entries.push((id, reading));
                }
                let names = (container.id.clone(), entry.id.clone());
                block.places.insert(names, place);
            }
        }
        block
    }

    pub(super) fn owner(&self) -> &str {
        &self.owner
    }

    /// The whole block, as the store takes it.
    pub(super) fn entries(&self) -> Vec<(SensorId, Reading)> {
        self.entries.clone()
    }

    /// Whether the update changed an entry: one that is known and of the same kind.
    pub(super) fn apply(&mut self, update: &EntryUpdate) -> bool {
        let names = (update.container_id.clone(), update.entry_id.clone());
        let place = self.places.get(&names);
        let entry = place.and_then(|&at| self.entries.get_mut(at));
        entry.is_some_and(|(_, reading)| convert::apply(reading, update))
    }
}
