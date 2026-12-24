//! The readings of one plugin and how an update finds them.

use std::collections::HashMap;
use std::sync::Arc;

use ip_sensors::{Reading, SensorId};

use super::{PluginSensors, SensorContainer, SensorEntry, convert};
use crate::{Container, EntryUpdate, PluginMetadata};

/// `containers[containerDto.Id] = ...` (`PluginHostConnection.cs:342`): of two with the same
/// id the last stays, in the place of the first.
fn last_of_each(containers: &[Container]) -> Vec<&Container> {
    let mut kept: Vec<&Container> = Vec::new();
    for container in containers {
        match kept.iter_mut().find(|held| held.id == container.id) {
            Some(held) => *held = container,
            None => kept.push(container),
        }
    }
    kept
}

pub(super) struct Block {
    /// The plugin folder whose host has it.
    owner: String,
    entries: Vec<(SensorId, Reading)>,
    /// Name of the plugin.
    name: String,
    /// Id and name of each container.
    containers: Vec<(String, String)>,
    /// For each entry, its place in `containers`.
    container_of: Vec<usize>,
    /// Container id and entry id to place in `entries`.
    places: HashMap<(String, String), usize>,
}

impl Block {
    /// The entries in the order of the host, which is `IndexOrder`. Of two with the same
    /// path the last is kept, and only its updates are seen (`SENSORHASH[id] = ...`).
    pub(super) fn new(owner: &str, plugin: &PluginMetadata, containers: &[Container]) -> Self {
        let plugin_id = &plugin.id;
        let containers = last_of_each(containers);
        let names = |c: &&Container| (c.id.clone(), c.name.clone());
        let mut block = Self {
            owner: owner.to_owned(),
            entries: Vec::new(),
            name: plugin.name.clone(),
            containers: containers.iter().map(names).collect(),
            container_of: Vec::new(),
            places: HashMap::new(),
        };
        let mut paths: HashMap<Arc<str>, usize> = HashMap::new();
        for (group, container) in containers.iter().enumerate() {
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
                    block.container_of[place] = group;
                } else {
                    block.entries.push((id, reading));
                    block.container_of.push(group);
                }
                let names = (container.id.clone(), entry.id.clone());
                block.places.insert(names, place);
            }
        }
        block
    }

    /// The containers that hold an entry, each with its own.
    pub(super) fn tree(&self, plugin_id: &str) -> PluginSensors {
        let containers = self.containers.iter().enumerate();
        let containers = containers.filter_map(|(group, (id, name))| {
            let entries = self.entries.iter().zip(&self.container_of);
            let entries: Vec<SensorEntry> = entries
                .filter(|(_, of)| **of == group)
                .map(|((id, reading), _)| SensorEntry {
                    name: Arc::clone(&reading.name),
                    id: id.clone(),
                })
                .collect();
            (!entries.is_empty()).then(|| SensorContainer {
                id: id.clone(),
                name: name.clone(),
                entries,
            })
        });
        PluginSensors {
            id: plugin_id.to_owned(),
            name: self.name.clone(),
            containers: containers.collect(),
        }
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
