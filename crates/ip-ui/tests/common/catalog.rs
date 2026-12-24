//! The catalogue as the program hands it over.

use ip_plugins::{Asset, Category, RegistryEntry, Release};
use ip_ui::{PluginRequest, Request};

use super::{TempDir, Ui, click, plugins_page, requests};

pub fn entry(repo: &str, name: &str, category: Category) -> RegistryEntry {
    RegistryEntry {
        repo: repo.to_owned(),
        name: name.to_owned(),
        description: format!("About {name}"),
        category,
        min_version: None,
        icon: None,
    }
}

pub fn release(version: &str) -> Release {
    Release {
        tag: format!("v{version}"),
        version: version.to_owned(),
        published_at: "2024-12-01T00:00:00Z".to_owned(),
        changelog: "- Faster".to_owned(),
        prerelease: false,
        asset: Some(Asset {
            name: "InfoPanel.Clock.zip".to_owned(),
            url: "https://github.com/me/InfoPanel.Clock/releases/a.zip".to_owned(),
            size: 1,
        }),
    }
}

pub fn asked_plugins(ui: &Ui) -> Vec<PluginRequest> {
    let plugin = |request: &Request| match request {
        Request::Plugin(request) => Some(request.clone()),
        _ => None,
    };
    requests(ui).iter().filter_map(plugin).collect()
}

pub fn clock() -> RegistryEntry {
    entry("me/InfoPanel.Clock", "Clock", Category::Utilities)
}

pub fn music() -> RegistryEntry {
    entry("you/InfoPanel.Music", "Music", Category::Media)
}

/// The Discover tab with the registry arrived.
pub fn discover(dir: &TempDir, cards: Vec<ip_ui::PluginCard>) -> Ui {
    let mut ui = plugins_page(dir, cards, |_| {});
    click(&mut ui, "Discover");
    let state = ui.state_mut().state_mut();
    state.catalog_loaded(Ok(vec![music(), clock()]));
    ui.run();
    ui
}
