//! A plugin that runs, updated from a ZIP. The nearest tests are those of
//! `plugins_added.rs`, which installs one that is not there yet and is at the limit of
//! lines, and those of `install.rs` of `ip-plugins`, which have no host.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;
mod plugin_bench;
mod windows_fake;

use std::fs;
use std::io::Write;

use common::Scratch;
use ip_ui::PluginRequest;
use plugin_bench::{FakeSystem, alone, ask, card, plugin_folder, program, running, said};
use windows_fake::{play, until};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

/// The archive of the plugin `name` in a version of its own.
fn version(name: &str, number: &str) -> Vec<u8> {
    let mut zip = ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let info = format!("[PluginInfo]\nName={name}\nVersion={number}\n");
    let files = [
        (format!("{name}.dll"), number),
        ("PluginInfo.ini".to_owned(), info.as_str()),
    ];
    for (file, content) in files {
        let options = SimpleFileOptions::default();
        zip.start_file(format!("{name}/{file}"), options).unwrap();
        zip.write_all(content.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// P08-45: a plugin that runs is updated from a ZIP: its host leaves, the files are
/// written and it starts again in the new version.
#[test]
fn a_plugin_that_runs_is_updated_from_a_zip_and_started_again() {
    let _turn = alone();
    let scratch = Scratch::new();
    let system = FakeSystem::new();
    let wiring = program(&scratch, &system, &[]);
    let folder = scratch.path().join("data/plugins/InfoPanel.Clock");
    plugin_folder(&folder, "InfoPanel.Clock");
    let zip = scratch.path().join("InfoPanel.Clock.zip");
    fs::write(&zip, version("InfoPanel.Clock", "2.0.0")).unwrap();
    let shown = |state: &ip_ui::AppState| {
        card(state, "InfoPanel.Clock")
            .filter(|card| !card.modules.is_empty())
            .and_then(|card| card.package.info.as_ref()?.version.clone())
    };
    play(&wiring, |window, _| {
        running(window, "InfoPanel.Clock");
        assert_eq!(shown(window.state().state()).as_deref(), Some("1.0.0"));
        ask(window, &scratch, PluginRequest::Import { zip: zip.clone() });
        until(window, "not updated", |state| {
            shown(state).as_deref() == Some("2.0.0")
        });
        let dll = folder.join("InfoPanel.Clock.dll");
        assert_eq!(fs::read_to_string(dll).unwrap(), "2.0.0");
        assert_eq!(
            said(&system.said, "InfoPanel.Clock"),
            ["InitializeAsync", "ShutdownAsync", "InitializeAsync"]
        );
    });
}
