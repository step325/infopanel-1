//! The Discover tab, over the public `plugins.json` (`PluginBrowserViewModel.cs`, without
//! account). Nearest: `an_archive_is_checked_before_the_program_installs_it`
//! (`plugins.rs`), about the installed plugins.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use ip_plugins::{Origin, RegistryEntry};
use ip_ui::PluginRequest;

fn repo(entry: &RegistryEntry) -> String {
    entry.repo.clone()
}

#[test]
fn the_registry_is_asked_once_and_listed_by_name() {
    let dir = TempDir::new();
    let mut ui = discover(&dir, Vec::new());
    assert_eq!(asked_plugins(&ui), [PluginRequest::LoadCatalog]);
    for text in ["Clock", "Music", "About Clock", "by me"] {
        assert!(says(&ui, text), "{text}");
    }
    click(&mut ui, "Installed");
    click(&mut ui, "Discover");
    assert_eq!(asked_plugins(&ui).len(), 1);
}

#[test]
fn a_failed_registry_can_be_asked_again() {
    let dir = TempDir::new();
    let mut ui = plugins_page(&dir, Vec::new(), |_| {});
    click(&mut ui, "Discover");
    ui.state_mut()
        .state_mut()
        .catalog_loaded(Err("no network".to_owned()));
    ui.run();
    assert!(says(&ui, "no network"));
    click(&mut ui, "Retry");
    assert_eq!(
        asked_plugins(&ui),
        [PluginRequest::LoadCatalog, PluginRequest::LoadCatalog]
    );
}

#[test]
fn the_search_and_the_category_filter_the_list() {
    let dir = TempDir::new();
    let mut ui = discover(&dir, Vec::new());
    write(&mut ui, "Search plugins", "ABOUT MU");
    assert!(shows(&ui, "Music") && !shows(&ui, "Clock"));
    write(&mut ui, "Search plugins", "about");
    choose(&mut ui, "Category", "Utilities");
    assert!(shows(&ui, "Clock") && !shows(&ui, "Music"));
}

#[test]
fn the_releases_of_a_plugin_are_asked_before_installing_it() {
    let dir = TempDir::new();
    let mut ui = discover(&dir, Vec::new());
    choose(&mut ui, "Category", "Utilities");
    assert!(!shows(&ui, "Install"));
    click(&mut ui, "Show releases");
    let load = PluginRequest::LoadReleases {
        repo: repo(&clock()),
    };
    assert_eq!(asked_plugins(&ui)[1], load);
    ui.state_mut()
        .state_mut()
        .releases_loaded(&repo(&clock()), Ok(vec![release("2.0.0")]));
    ui.run();
    assert!(says(&ui, "Latest version 2.0.0"));
    click(&mut ui, "What's New");
    assert!(says(&ui, "Faster"));
    click(&mut ui, "Install");
    let install = PluginRequest::Install {
        entry: Box::new(clock()),
        release: Box::new(release("2.0.0")),
        replace: None,
    };
    assert_eq!(asked_plugins(&ui)[2], install);
    ui.run();
    assert!(says(&ui, "Installing"));
    ui.state_mut().state_mut().install_finished(&repo(&clock()));
    ui.run();
    assert!(shows(&ui, "Install"));
}

#[test]
fn an_installed_plugin_offers_the_update_and_the_removal() {
    let dir = TempDir::new();
    let mine = card("InfoPanel.Clock", Origin::External, module("clock"));
    let mut ui = discover(&dir, vec![mine]);
    let load = PluginRequest::LoadReleases {
        repo: repo(&clock()),
    };
    assert_eq!(
        asked_plugins(&ui)[1],
        load,
        "asked for the installed ones alone"
    );
    assert_eq!(asked_plugins(&ui).len(), 2);
    assert!(shows(&ui, "Installed 1.2.0"));
    ui.state_mut()
        .state_mut()
        .releases_loaded(&repo(&clock()), Ok(vec![release("1.3.0")]));
    ui.run();
    assert!(shows(&ui, "Update available: 1.2.0 -> 1.3.0"));
    click(&mut ui, "Update");
    assert!(matches!(
        asked_plugins(&ui)[2],
        PluginRequest::Install { .. }
    ));
    // The removal waits for the end of the install.
    ui.state_mut().state_mut().install_finished(&repo(&clock()));
    ui.run();
    click(&mut ui, "Uninstall");
    click_last(&mut ui, "Uninstall");
    let key = "key-InfoPanel.Clock".to_owned();
    assert_eq!(asked_plugins(&ui)[3], PluginRequest::Uninstall { key });
}
