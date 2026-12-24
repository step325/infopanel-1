//! While the program installs, stops or removes a plugin nothing else is started on it
//! (`ControlEnabled` of `PluginProperties.xaml`). Nearest:
//! `a_bundled_plugin_cannot_be_removed_and_a_busy_one_is_locked` (`plugins.rs`), about
//! the switch alone, in a file at the limit of lines.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};
use ip_plugins::{ConfigType, Origin};

#[test]
fn the_card_of_a_busy_plugin_waits() {
    let dir = TempDir::new();
    let mut module = module("mine");
    module.actions = vec![action("Refresh", "Refresh now")];
    module.config_file_path = Some("mine.ini".to_owned());
    module.config_properties = vec![property("City", ConfigType::String, "Roma".into())];
    let mut running = card("InfoPanel.Mine", Origin::External, module);
    running.busy = true;
    let ui = plugins_page(&dir, vec![running], |_| {});
    for label in ["Refresh now", "Reload", "Open Config File"] {
        let button = ui.get_by_role_and_label(Role::Button, label);
        assert!(button.accesskit_node().is_disabled(), "{label}");
    }
    assert!(disabled(&ui, Role::TextInput, "City"));
}

#[test]
fn the_catalogue_starts_nothing_on_a_busy_plugin() {
    let dir = TempDir::new();
    let mine = card("InfoPanel.Clock", Origin::External, module("clock"));
    let mut ui = discover(&dir, vec![mine]);
    ui.state_mut()
        .state_mut()
        .releases_loaded(&clock().repo, Ok(vec![release("1.3.0")]));
    let busy = |ui: &mut Ui, busy| {
        ui.state_mut().state_mut().plugins.cards[0].busy = busy;
        ui.run();
    };
    busy(&mut ui, true);
    for label in ["Update", "Uninstall"] {
        assert!(disabled(&ui, Role::Button, label), "{label}");
    }
    busy(&mut ui, false);
    click(&mut ui, "Update");
    assert!(
        disabled(&ui, Role::Button, "Uninstall"),
        "while it installs"
    );
    ui.state_mut().state_mut().install_finished(&clock().repo);
    ui.run();
    assert!(!disabled(&ui, Role::Button, "Uninstall"));
}
