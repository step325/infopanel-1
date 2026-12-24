//! A sensor picked in one of the trees, given to the editor as plain data: the sensors
//! of the plugins come from the program, not from a crate the editor depends on.

use ip_model::{DisplayItem, SensorBinding, SensorType};

use crate::node::ItemId;
use crate::session::EditSession;

/// The identity of a sensor in its source.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SensorKey {
    /// An HWiNFO reading.
    HwInfo {
        /// Remote computer, -1 for this one.
        remote: i32,
        /// Sensor identifier.
        id: u32,
        /// Sensor instance.
        instance: u32,
        /// Reading identifier.
        entry: u32,
    },
    /// A LibreHardwareMonitor identifier.
    Libre(String),
    /// A plugin sensor identifier.
    Plugin(String),
}

impl SensorKey {
    /// The identifiers written under the tree, each with its label; the numbers of
    /// HWiNFO are in hexadecimal.
    pub fn identifiers(&self) -> Vec<(&'static str, String)> {
        match self {
            Self::HwInfo {
                id,
                instance,
                entry,
                ..
            } => [("Id", id), ("Instance", instance), ("Entry Id", entry)]
                .map(|(label, number)| (label, format!("0x{number:x}")))
                .into(),
            Self::Libre(id) | Self::Plugin(id) => vec![("Sensor Id", id.clone())],
        }
    }
}

/// What a row of a sensor tree says about its sensor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SensorPick {
    /// Its name, which the item takes.
    pub name: String,
    /// Its unit.
    pub unit: String,
    /// Which sensor it is.
    pub key: SensorKey,
    /// The format a plugin suggests for its table.
    pub table_format: Option<String>,
}

impl SensorPick {
    /// Points a binding to this sensor. The identifiers of the other sources stay.
    pub(crate) fn bind(&self, binding: &mut SensorBinding) {
        binding.sensor_name.clone_from(&self.name);
        match &self.key {
            SensorKey::HwInfo {
                remote,
                id,
                instance,
                entry,
            } => {
                binding.sensor_type = SensorType::HwInfo;
                binding.hw_info_remote_index = *remote;
                (binding.id, binding.instance, binding.entry_id) = (*id, *instance, *entry);
            }
            SensorKey::Libre(id) => {
                binding.sensor_type = SensorType::Libre;
                binding.libre_sensor_id.clone_from(id);
            }
            SensorKey::Plugin(id) => {
                binding.sensor_type = SensorType::Plugin;
                binding.plugin_sensor_id.clone_from(id);
            }
        }
    }
}

/// What "replace sensor" does: the item shows the sensor and keeps its look. An item
/// that shows none is left alone, and a table only takes the sensor of a plugin.
fn replace(item: &mut DisplayItem, pick: &SensorPick) {
    let (base, binding) = match item {
        DisplayItem::Sensor(it) => {
            it.unit.clone_from(&pick.unit);
            (&mut it.base, &mut it.binding)
        }
        DisplayItem::Graph(it) => (&mut it.base, &mut it.binding),
        DisplayItem::Bar(it) => (&mut it.base, &mut it.binding),
        DisplayItem::Donut(it) => (&mut it.base, &mut it.binding),
        DisplayItem::Gauge(it) => (&mut it.base, &mut it.binding),
        DisplayItem::SensorImage(it) => (&mut it.base, &mut it.binding),
        DisplayItem::HttpImage(it) => (&mut it.base, &mut it.binding),
        DisplayItem::TableSensor(it) => {
            let SensorKey::Plugin(id) = &pick.key else {
                return;
            };
            it.base.name.clone_from(&pick.name);
            it.sensor_name.clone_from(&pick.name);
            it.sensor_type = SensorType::Plugin;
            it.plugin_sensor_id.clone_from(id);
            if let Some(format) = &pick.table_format {
                it.table_format.clone_from(format);
            }
            return;
        }
        _ => return,
    };
    base.name.clone_from(&pick.name);
    pick.bind(binding);
}

/// Whether "replace sensor" would change the item.
fn takes(item: &DisplayItem, pick: &SensorPick) -> bool {
    match item {
        DisplayItem::TableSensor(_) => matches!(pick.key, SensorKey::Plugin(_)),
        DisplayItem::Sensor(_)
        | DisplayItem::Graph(_)
        | DisplayItem::Bar(_)
        | DisplayItem::Donut(_)
        | DisplayItem::Gauge(_)
        | DisplayItem::SensorImage(_)
        | DisplayItem::HttpImage(_) => true,
        _ => false,
    }
}

impl EditSession {
    /// Whether the first selected item can take this sensor.
    pub fn can_replace(&self, pick: &SensorPick) -> bool {
        let first = self.first_selected().and_then(|id| self.tree.find(id));
        first.is_some_and(|node| takes(&node.item, pick))
    }

    /// Gives the first selected item another sensor, as one step of the history.
    pub fn replace_sensor(&mut self, pick: &SensorPick) {
        let first: Option<ItemId> = self.first_selected();
        self.change(None, |tree, _| {
            if let Some(node) = first.and_then(|id| tree.find_mut(id)) {
                replace(&mut node.item, pick);
            }
        });
    }
}
