//! What the plugins page and the sensor tree show.

use ip_plugins::{HostManager, HostState, PluginSensors};
use ip_sensors::{SensorId, Snapshot, Value};
use ip_ui::{PluginCard, PluginRow};
use serde_json::Value as Json;

use super::book::{Book, Pending};

fn reported(value: &ip_plugins::ConfigValue) -> Json {
    use ip_plugins::ConfigValue;
    match value {
        ConfigValue::Null => Json::Null,
        ConfigValue::Boolean(value) => Json::from(*value),
        ConfigValue::Integer(value) => Json::from(*value),
        ConfigValue::Double(value) => Json::from(*value),
        ConfigValue::Text(value) => Json::from(value.as_str()),
    }
}

fn card(book: &Book, manager: Option<&HostManager>, at: usize) -> Option<PluginCard> {
    let package = book.packages.get(at)?;
    let key = &package.state_key;
    let refused = book.refused.get(key).map(|reason| HostState::Failed {
        reason: reason.clone(),
    });
    let state = refused.or_else(|| manager.and_then(|manager| manager.state(key)));
    let mut modules = manager.map_or_else(Vec::new, |manager| manager.plugins(key));
    for Pending {
        plugin_id,
        property,
        value,
        ..
    } in book.pending.iter().filter(|pending| pending.key == *key)
    {
        let module = modules.iter_mut().find(|module| module.id == *plugin_id);
        let settings = module.into_iter().flat_map(|m| &mut m.config_properties);
        for setting in settings.filter(|setting| setting.key == *property) {
            setting.value = reported(value);
        }
    }
    Some(PluginCard {
        enabled: book.off.is_enabled(key),
        state: state.unwrap_or(HostState::Off),
        usage: manager.and_then(|manager| manager.usage(key)),
        modules,
        busy: book.busy.contains(key),
        package: package.clone(),
    })
}

/// One card for each plugin folder.
pub(super) fn cards(book: &Book, manager: Option<&HostManager>) -> Vec<PluginCard> {
    let folders = 0..book.packages.len();
    folders.filter_map(|at| card(book, manager, at)).collect()
}

/// The unit of a reading and, for a table, the columns the plugin suggests.
fn described(snapshot: &Snapshot, id: &SensorId) -> (String, Option<String>) {
    let Some(reading) = snapshot.get(id) else {
        return (String::new(), None);
    };
    let table = match &reading.value {
        Value::Table(table) => Some(table.default_format.to_string()),
        _ => None,
    };
    (reading.unit.to_string(), table)
}

/// The entries of the loaded plugins, for the sensor tree.
pub(super) fn rows(catalog: Vec<PluginSensors>, snapshot: &Snapshot) -> Vec<PluginRow> {
    let mut rows = Vec::new();
    for plugin in catalog {
        for container in plugin.containers {
            for entry in container.entries {
                let SensorId::Plugin(path) = &entry.id else {
                    continue;
                };
                let (unit, table_format) = described(snapshot, &entry.id);
                rows.push(PluginRow {
                    plugin_id: plugin.id.clone(),
                    plugin_name: plugin.name.clone(),
                    container_id: container.id.clone(),
                    container_name: container.name.clone(),
                    id: path.to_string(),
                    name: entry.name.to_string(),
                    unit,
                    is_table: table_format.is_some(),
                    table_format,
                });
            }
        }
    }
    rows
}
