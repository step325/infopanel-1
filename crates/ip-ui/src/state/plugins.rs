//! The plugins and their catalogue, as the program hands them over.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use ip_plugins::{
    ConfigValue, HostState, HostUsage, PluginMetadata, PluginPackage, RegistryEntry, Release,
};

/// One plugin folder and its host.
#[derive(Debug, Clone, PartialEq)]
pub struct PluginCard {
    /// The folder and what its manifest says.
    pub package: PluginPackage,
    /// The user's choice: on or off.
    pub enabled: bool,
    /// Where its host stands.
    pub state: HostState,
    /// What the host consumes, while it runs.
    pub usage: Option<HostUsage>,
    /// The plugins it loaded, with their actions and current settings.
    pub modules: Vec<PluginMetadata>,
    /// Being installed, stopped or removed: its switch waits.
    pub busy: bool,
}

/// Something asked about the plugins.
#[derive(Debug, Clone, PartialEq)]
pub enum PluginRequest {
    /// Turn a plugin on or off.
    Enable {
        /// The plugin folder, as `plugins.bin` names it.
        key: String,
        /// On or off.
        on: bool,
    },
    /// Stop the host and launch a new one.
    Reload {
        /// The plugin folder.
        key: String,
    },
    /// Press a button of a plugin.
    Action {
        /// The plugin folder.
        key: String,
        /// The plugin.
        plugin_id: String,
        /// The method of the button.
        method: String,
    },
    /// Change a setting; the answer replaces the settings of the module.
    Setting {
        /// The plugin folder.
        key: String,
        /// The plugin.
        plugin_id: String,
        /// The key of the setting.
        property: String,
        /// Its new value.
        value: ConfigValue,
    },
    /// Stop a plugin and delete its folder.
    Uninstall {
        /// The plugin folder.
        key: String,
    },
    /// Install an archive the user chose, already checked.
    Import {
        /// The archive.
        zip: PathBuf,
    },
    /// Read `plugins.json`; the answer is `AppState::catalog_loaded`.
    LoadCatalog,
    /// Read the releases of a repository; the answer is `AppState::releases_loaded`.
    LoadReleases {
        /// `owner/name`.
        repo: String,
    },
    /// Download and install a release; the answer is `AppState::install_finished`, or
    /// `AppState::ask_replace`.
    Install {
        /// The plugin of the catalogue.
        entry: Box<RegistryEntry>,
        /// The release to install.
        release: Box<Release>,
        /// The folder the user agreed to write over, after `ask_replace`.
        replace: Option<String>,
    },
}

/// An install that would write over a folder that may hold another plugin
/// (`CatalogError::OtherPlugin`).
#[derive(Debug, Clone, PartialEq)]
pub struct PluginReplacement {
    /// The plugin being installed.
    pub entry: RegistryEntry,
    /// Its release.
    pub release: Release,
    /// The folder that would be written over.
    pub folder: String,
    /// What the folder says it is.
    pub hub: Option<String>,
}

/// Something read from the network.
#[derive(Debug, Clone)]
pub(crate) enum Loading<T> {
    Waiting,
    Ready(T),
    Failed(String),
}

#[derive(Debug, Clone, Default)]
pub(crate) struct CatalogShown {
    pub registry: Option<Loading<Vec<RegistryEntry>>>,
    pub releases: HashMap<String, Loading<Vec<Release>>>,
    pub installing: HashSet<String>,
}

/// The plugins of this computer and the catalogue.
#[derive(Debug, Clone, Default)]
pub struct Plugins {
    /// The plugin folders, filled by the program.
    pub cards: Vec<PluginCard>,
    /// The folder of the added plugins.
    pub folder: PathBuf,
    /// What the user is to know about the plugins as a whole, filled by the program.
    pub notes: Vec<String>,
    pub(crate) catalog: CatalogShown,
    pub(crate) replacement: Option<PluginReplacement>,
}
