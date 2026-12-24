//! What is asked about the plugins, and the answers of the catalogue.

use ip_plugins::{ConfigValue, RegistryEntry, Release};
use serde_json::Value;

use super::plugins::Loading;
use super::{AppState, PluginReplacement, PluginRequest, Request};

/// The value as the host would report it.
fn reported(value: &ConfigValue) -> Value {
    match value {
        ConfigValue::Null => Value::Null,
        ConfigValue::Boolean(value) => Value::from(*value),
        ConfigValue::Integer(value) => Value::from(*value),
        ConfigValue::Double(value) => Value::from(*value),
        ConfigValue::Text(value) => Value::from(value.as_str()),
    }
}

impl AppState {
    pub(crate) fn ask_plugins(&mut self, request: PluginRequest) {
        self.ask(Request::Plugin(request));
    }

    /// Turns a plugin on or off, as shown at once.
    pub(crate) fn switch_plugin(&mut self, key: &str, on: bool) {
        let cards = self.plugins.cards.iter_mut();
        for card in cards.filter(|card| card.package.state_key == key) {
            card.enabled = on;
        }
        let key = key.to_owned();
        self.ask_plugins(PluginRequest::Enable { key, on });
    }

    /// Shows the new value of a setting until the host answers, and sends it.
    pub(crate) fn change_setting(
        &mut self,
        (key, plugin_id, property): (&str, &str, &str),
        value: ConfigValue,
    ) {
        let cards = self.plugins.cards.iter_mut();
        let module = cards
            .filter(|card| card.package.state_key == key)
            .flat_map(|card| card.modules.iter_mut())
            .find(|module| module.id == plugin_id);
        let mut settings = module
            .into_iter()
            .flat_map(|m| m.config_properties.iter_mut());
        if let Some(setting) = settings.find(|setting| setting.key == property) {
            setting.value = reported(&value);
        }
        self.ask_plugins(PluginRequest::Setting {
            key: key.to_owned(),
            plugin_id: plugin_id.to_owned(),
            property: property.to_owned(),
            value,
        });
    }

    pub(crate) fn load_catalog(&mut self) {
        self.plugins.catalog.registry = Some(Loading::Waiting);
        self.ask_plugins(PluginRequest::LoadCatalog);
    }

    pub(crate) fn load_releases(&mut self, repo: &str) {
        let waiting = Loading::Waiting;
        self.plugins
            .catalog
            .releases
            .insert(repo.to_owned(), waiting);
        let repo = repo.to_owned();
        self.ask_plugins(PluginRequest::LoadReleases { repo });
    }

    pub(crate) fn install_plugin(
        &mut self,
        entry: RegistryEntry,
        release: Release,
        replace: Option<String>,
    ) {
        self.plugins.catalog.installing.insert(entry.repo.clone());
        self.ask_plugins(PluginRequest::Install {
            entry: Box::new(entry),
            release: Box::new(release),
            replace,
        });
    }

    /// The plugins of `plugins.json`, or why they could not be read.
    pub fn catalog_loaded(&mut self, registry: Result<Vec<RegistryEntry>, String>) {
        let loaded = match registry {
            Ok(entries) => Loading::Ready(entries),
            Err(reason) => Loading::Failed(reason),
        };
        self.plugins.catalog.registry = Some(loaded);
    }

    /// The releases of a repository, or why they could not be read.
    pub fn releases_loaded(&mut self, repo: &str, releases: Result<Vec<Release>, String>) {
        let loaded = match releases {
            Ok(releases) => Loading::Ready(releases),
            Err(reason) => Loading::Failed(reason),
        };
        self.plugins
            .catalog
            .releases
            .insert(repo.to_owned(), loaded);
    }

    /// An install has ended, well or not: the outcome is told with `notify`.
    pub fn install_finished(&mut self, repo: &str) {
        self.plugins.catalog.installing.remove(repo);
    }

    /// Asks the user whether an install may write over a folder.
    pub fn ask_replace(&mut self, replacement: PluginReplacement) {
        self.install_finished(&replacement.entry.repo);
        self.plugins.replacement = Some(replacement);
    }
}
