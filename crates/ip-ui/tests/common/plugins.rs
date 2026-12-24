//! Plugins as the program hands them over.

use std::path::PathBuf;

use ip_plugins::{
    ConfigProperty, ConfigType, HostState, HostUsage, Origin, PluginAction, PluginInfo,
    PluginMetadata, PluginPackage,
};
use ip_ui::{AppState, Page, PluginCard};
use serde_json::Value;

use super::{Fake, TempDir, Ui, on_page, state};

pub fn package(folder: &str, origin: Origin) -> PluginPackage {
    let path = PathBuf::from("plugins-folder").join(folder);
    PluginPackage {
        folder_name: folder.to_owned(),
        dll_path: path.join(format!("{folder}.dll")),
        state_key: format!("key-{folder}"),
        folder: path,
        origin,
        info: Some(PluginInfo {
            name: Some(folder.to_owned()),
            author: Some("someone".to_owned()),
            version: Some("1.2.0".to_owned()),
            description: Some(format!("What {folder} does")),
            website: Some(format!("https://example.org/{folder}")),
        }),
        hub: None,
    }
}

/// A running plugin with one module.
pub fn card(folder: &str, origin: Origin, module: PluginMetadata) -> PluginCard {
    PluginCard {
        package: package(folder, origin),
        enabled: true,
        state: HostState::Running,
        usage: Some(HostUsage {
            cpu_percent: 12.34,
            memory_bytes: Some(157_286_400),
            update_times: Vec::new(),
        }),
        modules: vec![module],
        busy: false,
    }
}

pub fn module(id: &str) -> PluginMetadata {
    PluginMetadata {
        id: id.to_owned(),
        name: format!("Module {id}"),
        is_configurable: true,
        ..PluginMetadata::default()
    }
}

pub fn action(method: &str, label: &str) -> PluginAction {
    PluginAction {
        method_name: method.to_owned(),
        display_name: label.to_owned(),
    }
}

pub fn property(key: &str, kind: ConfigType, value: Value) -> ConfigProperty {
    ConfigProperty {
        key: key.to_owned(),
        display_name: key.to_owned(),
        kind,
        value,
        ..ConfigProperty::default()
    }
}

/// The plugins page over these cards.
pub fn plugins_page(
    dir: &TempDir,
    cards: Vec<PluginCard>,
    setup: impl FnOnce(&mut AppState),
) -> Ui {
    let mut state = state(dir, &["One"]);
    state.plugins.cards = cards;
    setup(&mut state);
    on_page(state, Page::Plugins, Fake::default())
}

pub fn requests(ui: &Ui) -> &[ip_ui::Request] {
    &ui.state().backend().requests
}
