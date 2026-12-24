//! What the manager tells the rest of the program.

use std::collections::BTreeMap;
use std::time::Duration;

use crate::{ConfigProperty, Container, Notification, PluginMetadata};

/// Where the host of a plugin folder stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostState {
    /// Turned off by the user, or stopped.
    Off,
    /// Being launched and initialized.
    Starting,
    /// Still initializing after the time it normally takes; it goes on.
    StartingSlowly,
    /// Its plugins are loaded.
    Running,
    /// It failed and another one will be launched.
    Restarting {
        /// Why it failed.
        reason: String,
        /// Time until the next one.
        delay: Duration,
    },
    /// Given up after too many failures. Turning it on again gives it new chances.
    Failed {
        /// Why the last one failed.
        reason: String,
    },
}

/// What happens to the hosts, in order for each one.
#[derive(Debug)]
pub enum HostEvent {
    /// The state of a host changed.
    State {
        /// The plugin folder.
        key: String,
        /// Its new state.
        state: HostState,
    },
    /// A host has loaded its plugins: register their entries.
    Loaded {
        /// The plugin folder.
        key: String,
        /// The plugins, with images already at their latest size.
        plugins: Vec<PluginMetadata>,
        /// Their containers, by plugin id.
        containers: BTreeMap<String, Vec<Container>>,
    },
    /// The plugins of a host are gone: forget their entries and images.
    Unloaded {
        /// The plugin folder.
        key: String,
        /// The ids that were loaded.
        plugin_ids: Vec<String>,
    },
    /// The settings of a plugin changed after the call that changed them had given up.
    /// [`settings`](super::HostManager::settings) has the latest ones.
    Settings {
        /// The plugin folder.
        key: String,
        /// The plugin.
        plugin_id: String,
        /// All of its settings, as the late answer gave them.
        properties: Vec<ConfigProperty>,
    },
    /// A notification of a host other than `OnPluginsLoaded`.
    Notification {
        /// The plugin folder.
        key: String,
        /// What the host said.
        notification: Notification,
    },
    /// A message of a host that could not be read; the connection goes on.
    BadMessage {
        /// The plugin folder.
        key: String,
        /// What is wrong with it.
        reason: String,
    },
}
