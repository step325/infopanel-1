//! What the catalogue asks before writing over a folder, and where it links. Nearest:
//! `the_releases_of_a_plugin_are_asked_before_installing_it` (`plugin_catalog.rs`), an
//! install nothing stands against.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use ip_ui::{PluginReplacement, PluginRequest};

#[test]
fn replacing_another_plugin_is_asked_to_the_user() {
    let dir = TempDir::new();
    let mut ui = discover(&dir, Vec::new());
    let replacement = PluginReplacement {
        entry: clock(),
        release: release("2.0.0"),
        folder: "InfoPanel.Clock".to_owned(),
        hub: Some("other/InfoPanel.Clock".to_owned()),
    };
    ui.state_mut().state_mut().ask_replace(replacement.clone());
    ui.run();
    assert!(says(&ui, "other/InfoPanel.Clock"));
    click(&mut ui, "Cancel");
    assert_eq!(asked_plugins(&ui).len(), 1);
    ui.state_mut().state_mut().ask_replace(replacement);
    ui.run();
    click(&mut ui, "Replace");
    let install = PluginRequest::Install {
        entry: Box::new(clock()),
        release: Box::new(release("2.0.0")),
        replace: Some("InfoPanel.Clock".to_owned()),
    };
    assert_eq!(asked_plugins(&ui)[1], install);
}

#[test]
fn the_page_of_a_repository_is_opened() {
    let dir = TempDir::new();
    let mut ui = discover(&dir, Vec::new());
    choose(&mut ui, "Category", "Utilities");
    click(&mut ui, "GitHub");
    let links = &ui.state().backend().opened_links;
    assert_eq!(links, &["https://github.com/me/InfoPanel.Clock"]);
}
