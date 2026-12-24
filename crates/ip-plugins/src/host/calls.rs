//! What the interface and the hot keys ask of the plugins. The connection is looked up at
//! every call, so after a restart it is the new one.

use std::sync::Arc;
use std::thread;
use std::time::Duration;

use super::manager::unknown;
use super::slot::{Applied, HostClient, Link, Slot};
use super::{HostError, HostManager};
use crate::{ConfigProperty, ConfigValue, Error, Pending};

/// What a running host consumes.
#[derive(Debug, Clone, PartialEq)]
pub struct HostUsage {
    /// Processor use of the whole process, from 0 to 100; 0 until the host says.
    pub cpu_percent: f64,
    /// Memory of the process.
    pub memory_bytes: Option<u64>,
    /// Plugin id and duration of its last update, in milliseconds.
    pub update_times: Vec<(String, i64)>,
}

impl HostManager {
    fn running(&self, key: &str) -> Result<(Arc<Slot>, Link), HostError> {
        let hosts = self.hosts();
        let entry = hosts.get(key).ok_or_else(|| unknown(key))?;
        let slot = entry.session.as_ref().map(|session| session.slot.clone());
        let linked = slot.and_then(|slot| slot.link().map(|link| (slot, link)));
        linked.ok_or_else(|| HostError::NotRunning(key.to_owned()))
    }

    /// Runs a button of a plugin and waits for it. A failure of the action itself arrives
    /// as `OnPluginError`.
    pub fn invoke_action(&self, key: &str, plugin_id: &str, method: &str) -> Result<(), HostError> {
        let (_, link) = self.running(key)?;
        let call = link.client.invoke_action(plugin_id, method)?;
        Ok(call.wait(self.timings.call)?)
    }

    /// The same, for a hot key that knows only the plugin: its id ignores the case, the
    /// method does not (`PluginMonitor.cs:442-471`).
    pub fn invoke_hotkey(&self, plugin_id: &str, method: &str) -> Result<(), HostError> {
        let wanted = plugin_id.to_lowercase();
        let found = self.hosts().iter().find_map(|(key, entry)| {
            let plugins = entry.session.as_ref()?.slot.plugins();
            let plugin = plugins.into_iter().find(|plugin| {
                let mut actions = plugin.actions.iter();
                plugin.id.to_lowercase() == wanted
                    && actions.any(|action| action.method_name == method)
            })?;
            Some((key.clone(), plugin.id))
        });
        let Some((key, id)) = found else {
            return Err(HostError::NoAction {
                plugin_id: plugin_id.to_owned(),
                method: method.to_owned(),
            });
        };
        self.invoke_action(&key, &id, method)
    }

    /// The settings of a plugin as last heard from its host; empty while it is not running.
    pub fn settings(&self, key: &str, plugin_id: &str) -> Vec<ConfigProperty> {
        let plugins = self.plugins(key);
        let plugin = plugins.into_iter().find(|plugin| plugin.id == plugin_id);
        plugin.map_or_else(Vec::new, |plugin| plugin.config_properties)
    }

    /// Changes one setting and gives back all of them, the changed one too: the plugin may
    /// have refused or corrected it, or changed others. After a timeout, an answer that still
    /// comes updates [`settings`](Self::settings) and is told by
    /// [`HostEvent::Settings`](super::HostEvent).
    pub fn apply_setting(
        &self,
        key: &str,
        plugin_id: &str,
        property: &str,
        value: &ConfigValue,
    ) -> Result<Vec<ConfigProperty>, HostError> {
        let (slot, link) = self.running(key)?;
        let call = link.client.apply_config(plugin_id, property, value)?;
        let (order, answer) = match call.wait_or_keep(self.timings.call) {
            Ok(answered) => answered,
            Err(late) => {
                store_late(slot, link.client, plugin_id.to_owned(), late)?;
                return Err(Error::Timeout.into());
            }
        };
        let settings = answer?;
        if settings.is_empty() {
            return Err(HostError::NotConfigurable(plugin_id.to_owned()));
        }
        slot.store_settings(&Applied {
            from: &link.client,
            order,
            plugin_id,
            settings: &settings,
        });
        Ok(settings)
    }

    /// Consumption of a running host; `None` otherwise. The memory is read now.
    pub fn usage(&self, key: &str) -> Option<HostUsage> {
        let (slot, link) = self.running(key).ok()?;
        let samples = slot.performance();
        Some(HostUsage {
            cpu_percent: samples.first().map_or(0.0, |sample| sample.cpu_percent),
            memory_bytes: self.launcher().memory_bytes(link.pid),
            update_times: samples
                .into_iter()
                .map(|sample| (sample.plugin_id, sample.update_time_milliseconds))
                .collect(),
        })
    }
}

/// The original waits without a limit and takes the settings of the answer however late
/// (`PluginHostConnection.cs:186`, `PluginsViewModel.cs:457-478`). The thread ends with the
/// answer or with the connection.
fn store_late(
    slot: Arc<Slot>,
    from: HostClient,
    plugin_id: String,
    call: Pending<Vec<ConfigProperty>>,
) -> Result<(), HostError> {
    let work = move || {
        // Still unanswered after that long, or closed: nothing to keep.
        let Ok((order, Ok(settings))) = call.wait_or_keep(Duration::MAX) else {
            return;
        };
        if !settings.is_empty() {
            slot.store_late_settings(&Applied {
                from: &from,
                order,
                plugin_id: &plugin_id,
                settings: &settings,
            });
        }
    };
    let name = "plugin-late-answer".to_owned();
    thread::Builder::new().name(name).spawn(work)?;
    Ok(())
}
