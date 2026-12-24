//! What the program knows of the plugin folders besides what their hosts say.

use std::collections::{HashMap, HashSet};

use ip_plugins::{ConfigValue, DisabledPlugins, PluginPackage};

/// A setting sent to a host and not yet answered.
#[derive(Debug, Clone)]
pub(super) struct Pending {
    pub(super) key: String,
    pub(super) plugin_id: String,
    pub(super) property: String,
    pub(super) value: ConfigValue,
}

impl Pending {
    pub(super) fn is(&self, key: &str, plugin_id: &str, property: &str) -> bool {
        self.key == key && self.plugin_id == plugin_id && self.property == property
    }
}

#[derive(Debug, Default)]
pub(super) struct Book {
    pub(super) packages: Vec<PluginPackage>,
    /// The plugins the user turned off, as `plugins.bin` holds them.
    pub(super) off: DisabledPlugins,
    /// Why a folder has no host.
    pub(super) refused: HashMap<String, String>,
    /// Being installed, stopped or removed.
    pub(super) busy: HashSet<String>,
    pub(super) pending: Vec<Pending>,
    /// What the user is to know of the plugins as a whole.
    pub(super) notes: Vec<String>,
}

impl Book {
    pub(super) fn package(&self, key: &str) -> Option<&PluginPackage> {
        self.packages
            .iter()
            .find(|package| package.state_key == key)
    }
}
