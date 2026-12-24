//! The settings kept from the answers to `ApplyConfigAsync`, in the order the host gave
//! them: the threads that waited for them may run in any order.

use super::{Cell, HostClient, Slot};
use crate::{ConfigProperty, HostEvent};

/// One answer to `ApplyConfigAsync`.
pub(in crate::host) struct Applied<'a> {
    /// The connection that was asked.
    pub(in crate::host) from: &'a HostClient,
    /// Which one it is among the answers of that connection.
    pub(in crate::host) order: u64,
    pub(in crate::host) plugin_id: &'a str,
    pub(in crate::host) settings: &'a [ConfigProperty],
}

/// Keeps the settings, unless their connection is gone or a later answer is already in.
fn keep(cell: &mut Cell, applied: &Applied<'_>) -> bool {
    let link = cell.link.as_ref();
    let current = link.is_some_and(|link| link.client.is_same(applied.from));
    let last = cell.applied.get(applied.plugin_id);
    let newer = last.is_none_or(|last| *last < applied.order);
    let mut plugins = cell.plugins.iter_mut();
    let plugin = plugins.find(|plugin| plugin.id == applied.plugin_id);
    let Some(plugin) = plugin.filter(|_| current && newer) else {
        return false;
    };
    plugin.config_properties = applied.settings.to_vec();
    let id = applied.plugin_id.to_owned();
    cell.applied.insert(id, applied.order);
    true
}

impl Slot {
    /// Keeps the answer of a call whose caller is still there and gets it too.
    pub(in crate::host) fn store_settings(&self, applied: &Applied<'_>) {
        keep(&mut self.cell(), applied);
    }

    /// Keeps the answer nobody waits for any more, and says so.
    pub(in crate::host) fn store_late_settings(&self, applied: &Applied<'_>) {
        let mut cell = self.cell();
        if keep(&mut cell, applied) {
            self.emit(HostEvent::Settings {
                key: self.key.clone(),
                plugin_id: applied.plugin_id.to_owned(),
                properties: applied.settings.to_vec(),
            });
        }
    }
}
