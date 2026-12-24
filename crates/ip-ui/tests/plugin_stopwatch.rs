//! The hotkeys of the bundled stopwatch (`PluginProperties.xaml:367-450`). Nearest:
//! `a_card_shows_what_the_plugin_says_and_what_it_consumes` (`plugins.rs`), about any
//! card, in a file at the limit of lines.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use ip_model::Shortcut;
use ip_plugins::Origin;
use ip_ui::Change;

const EMPTY: &str = "Click and press a key combo (optional)";

#[test]
fn the_stopwatch_has_its_three_hotkeys() {
    let dir = TempDir::new();
    let mut watch = card("InfoPanel.StopWatch", Origin::Bundled, module("watch"));
    watch.enabled = false;
    let mut ui = plugins_page(&dir, vec![watch], |_| {});
    for slot in ["Start", "Stop", "Reset"] {
        assert_eq!(captured(&ui, slot), EMPTY, "{slot}");
    }
    capture(&mut ui, "Start", Modifiers::NONE, Key::S);
    assert!(says(&ui, "At least one modifier key"));
    assert_eq!(captured(&ui, "Start"), EMPTY);
    assert!(told(&ui).is_empty());
    let chord = Modifiers::CTRL | Modifiers::SHIFT;
    capture(&mut ui, "Stop", chord, Key::S);
    assert_eq!(captured(&ui, "Stop"), "Ctrl+Shift+S");
    let saved = Shortcut {
        modifiers: "Control Shift".to_owned(),
        key: "S".to_owned(),
    };
    assert_eq!(ui.state().state().settings.stopwatch.stop, saved);
    assert_eq!(told(&ui), [Change::Settings]);
    ui.get_all_by_label("Clear").nth(1).unwrap().click();
    ui.run();
    let cleared = &ui.state().state().settings.stopwatch.stop;
    assert_eq!(*cleared, Shortcut::default());
    assert_eq!(captured(&ui, "Stop"), EMPTY);
}

#[test]
fn another_plugin_has_none() {
    let dir = TempDir::new();
    let mine = card("InfoPanel.Mine", Origin::External, module("mine"));
    let ui = plugins_page(&dir, vec![mine], |_| {});
    assert!(!shows(&ui, "Clear"));
}
