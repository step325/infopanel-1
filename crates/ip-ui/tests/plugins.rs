//! The plugins page (`PluginsPage.xaml`, `PluginProperties.xaml`). Nearest:
//! `the_menu_changes_page` (`navigation.rs`), which prepares no plugin.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

use common::*;
use eframe::egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};
use ip_plugins::{HostState, Origin};
use ip_ui::PluginRequest;

#[test]
fn a_card_shows_what_the_plugin_says_and_what_it_consumes() {
    let dir = TempDir::new();
    let cards = vec![
        card("InfoPanel.Extras", Origin::Bundled, module("system")),
        card("InfoPanel.Mine", Origin::External, module("mine")),
    ];
    let mut ui = plugins_page(&dir, cards, |_| {});
    for text in [
        "Bundled Plugins",
        "User Plugins",
        "InfoPanel.Extras",
        "Module mine",
        "What InfoPanel.Mine does",
    ] {
        assert!(shows(&ui, text), "{text}");
    }
    assert!(says(&ui, "v1.2.0 by someone"));
    assert!(says(&ui, "CPU 12.3%"));
    assert!(says(&ui, "MEM 150.0 MB"));
    assert!(says(
        &ui,
        "Plugins run under the same privileges as InfoPanel"
    ));
    click_last(&mut ui, "https://example.org/InfoPanel.Mine");
    let links = &ui.state().backend().opened_links;
    assert_eq!(links, &["https://example.org/InfoPanel.Mine"]);
}

/// The website comes from a file of the plugin: only a web address is opened.
#[test]
fn a_website_that_is_not_a_web_address_is_not_a_link() {
    let dir = TempDir::new();
    let mut bad = card("InfoPanel.Bad", Origin::External, module("bad"));
    bad.package.info.as_mut().unwrap().website = Some(r"C:\Windows\calc.exe".to_owned());
    let mut ui = plugins_page(&dir, vec![bad], |_| {});
    assert!(shows(&ui, r"C:\Windows\calc.exe"));
    click(&mut ui, r"C:\Windows\calc.exe");
    assert!(ui.state().backend().opened_links.is_empty());
}

#[test]
fn switching_a_plugin_off_asks_the_program_and_offers_the_removal() {
    let dir = TempDir::new();
    let cards = vec![card("InfoPanel.Mine", Origin::External, module("mine"))];
    let mut ui = plugins_page(&dir, cards, |_| {});
    assert!(!shows(&ui, "Uninstall plugin"), "only while it is off");
    click(&mut ui, "Enabled");
    let off = PluginRequest::Enable {
        key: "key-InfoPanel.Mine".to_owned(),
        on: false,
    };
    assert_eq!(asked_plugins(&ui), [off]);
    assert!(shows(&ui, "Plugin not loaded."));
    assert!(!shows(&ui, "Module mine"));
    click(&mut ui, "Uninstall plugin");
    assert!(says(&ui, "This will delete the plugin folder from disk."));
    click(&mut ui, "Cancel");
    assert_eq!(asked_plugins(&ui).len(), 1);
    click(&mut ui, "Uninstall plugin");
    click_last(&mut ui, "Uninstall");
    let uninstall = PluginRequest::Uninstall {
        key: "key-InfoPanel.Mine".to_owned(),
    };
    assert_eq!(asked_plugins(&ui)[1], uninstall);
}

#[test]
fn a_bundled_plugin_cannot_be_removed_and_a_busy_one_is_locked() {
    let dir = TempDir::new();
    let mut bundled = card("InfoPanel.Extras", Origin::Bundled, module("system"));
    bundled.enabled = false;
    bundled.busy = true;
    let ui = plugins_page(&dir, vec![bundled], |_| {});
    assert!(!shows(&ui, "Uninstall plugin"));
    let switch = ui.get_by_role_and_label(Role::CheckBox, "Enabled");
    assert!(switch.accesskit_node().is_disabled());
}

#[test]
fn a_host_that_fails_is_told_about() {
    let dir = TempDir::new();
    let mut failed = card("InfoPanel.Mine", Origin::External, module("mine"));
    failed.state = HostState::Failed {
        reason: "no runtime".to_owned(),
    };
    failed.usage = None;
    let ui = plugins_page(&dir, vec![failed], |_| {});
    assert!(says(&ui, "Failed: no runtime"));
    assert!(!says(&ui, "CPU"));
}

#[test]
fn actions_reload_and_the_config_file_are_reached() {
    let dir = TempDir::new();
    let mut watch = module("watch");
    watch.actions = vec![action("Start", "Start stopwatch")];
    watch.config_file_path = Some("watch.config.json".to_owned());
    let cards = vec![card("InfoPanel.StopWatch", Origin::Bundled, watch)];
    let mut ui = plugins_page(&dir, cards, |_| {});
    let key = "key-InfoPanel.StopWatch".to_owned();
    click(&mut ui, "Start stopwatch");
    click(&mut ui, "Reload");
    click(&mut ui, "Open Config File");
    let invoke = PluginRequest::Action {
        key: key.clone(),
        plugin_id: "watch".to_owned(),
        method: "Start".to_owned(),
    };
    assert_eq!(asked_plugins(&ui), [invoke, PluginRequest::Reload { key }]);
    let opened = &ui.state().backend().opened_files;
    assert_eq!(opened, &[PathBuf::from("watch.config.json")]);
}

#[test]
fn the_plugins_folder_is_opened() {
    let dir = TempDir::new();
    let mut ui = plugins_page(&dir, Vec::new(), |state| {
        state.plugins.folder = PathBuf::from("added");
    });
    click(&mut ui, "Open Plugins Folder");
    assert_eq!(
        ui.state().backend().opened_folders,
        [PathBuf::from("added")]
    );
}

/// A ZIP holding these files.
fn zip(path: &Path, names: &[&str]) {
    let mut writer = zip::ZipWriter::new(File::create(path).unwrap());
    for name in names {
        let options = zip::write::SimpleFileOptions::default();
        writer.start_file(*name, options).unwrap();
        writer.write_all(b"x").unwrap();
    }
    writer.finish().unwrap();
}

#[test]
fn an_archive_is_checked_before_the_program_installs_it() {
    let dir = TempDir::new();
    let good = dir.path().join("InfoPanel.Mine.zip");
    zip(&good, &["InfoPanel.Mine/InfoPanel.Mine.dll"]);
    let broken = dir.path().join("InfoPanel.Broken.zip");
    std::fs::write(&broken, b"not a zip").unwrap();
    let mut ui = plugins_page(&dir, Vec::new(), |_| {});
    click(&mut ui, "Import Plugin");
    assert_eq!(ui.state().backend().asked_extensions, ["zip"]);
    assert!(asked_plugins(&ui).is_empty(), "nothing was picked");
    ui.state_mut().backend_mut().file = Some(broken);
    click(&mut ui, "Import Plugin");
    assert!(says(&ui, "broken archive"));
    assert!(asked_plugins(&ui).is_empty());
    ui.state_mut().backend_mut().file = Some(good.clone());
    click(&mut ui, "Import Plugin");
    assert_eq!(asked_plugins(&ui), [PluginRequest::Import { zip: good }]);
}
