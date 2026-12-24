//! What is judged and stopped before an install, from the catalogue or from a file. The
//! nearest tests are those of `plugins_added.rs`, which is near the limit of lines.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;
mod plugin_bench;
mod windows_fake;

use std::fs;
use std::path::PathBuf;

use common::Scratch;
use egui_kittest::kittest::Queryable;
use ip_plugins::{Registry, parse_releases};
use ip_ui::PluginRequest;
use plugin_bench::{CLOCK_REPO, FakeSystem, alone, archive, ask, plugin_folder, program};
use plugin_bench::{protect, running, said};
use windows_fake::{Window, frame, play, until};

/// Publishes `bytes` as the release of the clock and gives what "Install" asks.
fn install(system: &FakeSystem, bytes: Vec<u8>, replace: Option<&str>) -> PluginRequest {
    let size = bytes.len();
    system.publish(bytes);
    let registry = format!(r#"{{"plugins":[{{"repo":"{CLOCK_REPO}","name":"Clock"}}]}}"#);
    let registry = Registry::parse(registry.as_bytes()).unwrap();
    let release = format!(
        r#"[{{"tag_name":"v2.0.0","assets":[{{"name":"InfoPanel.Clock.zip","size":{size},
        "browser_download_url":"https://github.com/{CLOCK_REPO}/releases/download/v2/x.zip"}}]}}]"#
    );
    PluginRequest::Install {
        entry: Box::new(registry.entries()[0].clone()),
        release: Box::new(parse_releases(release.as_bytes()).unwrap().remove(0)),
        replace: replace.map(str::to_owned),
    }
}

fn shown(window: &mut Window, text: &str) {
    let started = std::time::Instant::now();
    while window.query_all_by_label_contains(text).count() == 0 {
        assert!(started.elapsed().as_secs() < 10, "not told: {text}");
        frame(window);
    }
}

fn library(external: &std::path::Path, name: &str) -> PathBuf {
    external.join(name).join(format!("{name}.dll"))
}

/// Two folders marked as the plugin of the catalogue: one is taken for the installed
/// one, and the archive installs the other, which is judged too before it is written.
#[test]
fn the_folder_a_downloaded_archive_installs_is_judged_before_it_is_written() {
    let _turn = alone();
    let scratch = Scratch::new();
    let system = FakeSystem::new();
    let request = install(&system, archive("InfoPanel.Loose"), None);
    let mut wiring = program(&scratch, &system, &[]);
    let external = protect(&scratch, &mut wiring);
    for name in ["InfoPanel.Aaa", "InfoPanel.Loose"] {
        fs::create_dir_all(external.join(name)).unwrap();
        fs::write(external.join(name).join(".hub"), CLOCK_REPO).unwrap();
    }
    play(&wiring, |window, _| {
        until(window, "no note", |state| !state.plugins.notes.is_empty());
        ask(window, &scratch, request.clone());
        shown(window, "Plugin not installed");
    });
    assert!(!library(&external, "InfoPanel.Loose").exists());
}

/// As 1ZeeN/InfoPanel.EasyBluetooth, whose archive holds InfoPanel.EasyBT/.
#[test]
fn an_archive_with_a_folder_not_named_after_the_repository_is_installed() {
    let _turn = alone();
    let scratch = Scratch::new();
    let system = FakeSystem::new();
    let request = install(&system, archive("InfoPanel.EasyBT"), None);
    let mut wiring = program(&scratch, &system, &[]);
    let external = protect(&scratch, &mut wiring);
    play(&wiring, |window, _| {
        ask(window, &scratch, request.clone());
        running(window, "InfoPanel.EasyBT");
    });
    assert!(library(&external, "InfoPanel.EasyBT").is_file());
}

/// The host of the plugin being updated leaves its files before they are written.
#[test]
fn an_update_from_the_catalogue_stops_the_host_and_starts_it_again() {
    let _turn = alone();
    let scratch = Scratch::new();
    let system = FakeSystem::new();
    let request = install(&system, archive("InfoPanel.Clock"), None);
    let mut wiring = program(&scratch, &system, &[]);
    let external = protect(&scratch, &mut wiring);
    plugin_folder(&external.join("InfoPanel.Clock"), "InfoPanel.Clock");
    play(&wiring, |window, _| {
        running(window, "InfoPanel.Clock");
        ask(window, &scratch, request.clone());
        shown(window, "InfoPanel.Clock was installed.");
        running(window, "InfoPanel.Clock");
    });
    assert_eq!(
        said(&system.said, "InfoPanel.Clock"),
        [
            "InitializeAsync",
            "ShutdownAsync",
            "InitializeAsync",
            "ShutdownAsync"
        ]
    );
}

/// Until the user agrees to write over another plugin, its host is not touched.
#[test]
fn the_host_of_another_plugin_is_stopped_only_once_the_user_agrees() {
    let _turn = alone();
    let scratch = Scratch::new();
    let system = FakeSystem::new();
    let request = install(&system, archive("InfoPanel.Other"), None);
    let mut wiring = program(&scratch, &system, &[]);
    let external = protect(&scratch, &mut wiring);
    plugin_folder(&external.join("InfoPanel.Other"), "InfoPanel.Other");
    let asked = || said(&system.said, "InfoPanel.Other");
    play(&wiring, |window, _| {
        running(window, "InfoPanel.Other");
        ask(window, &scratch, request.clone());
        window.state_mut().state_mut().go_to(ip_ui::Page::Plugins);
        shown(window, "would replace another plugin");
        assert_eq!(asked(), ["InitializeAsync"]);
        window.get_by_label("Replace").click();
        shown(window, "InfoPanel.Other was installed.");
        running(window, "InfoPanel.Other");
    });
    assert_eq!(
        asked()[..3],
        ["InitializeAsync", "ShutdownAsync", "InitializeAsync"]
    );
}

/// A folder that others can write is not written over from a file either.
#[test]
fn a_zip_is_not_installed_over_a_folder_that_others_can_write() {
    let _turn = alone();
    let scratch = Scratch::new();
    let system = FakeSystem::new();
    let mut wiring = program(&scratch, &system, &[]);
    let external = protect(&scratch, &mut wiring);
    let dll = library(&external, "InfoPanel.Loose");
    fs::create_dir_all(dll.parent().unwrap()).unwrap();
    fs::write(&dll, b"kept").unwrap();
    let zip = scratch.path().join("InfoPanel.Loose.zip");
    fs::write(&zip, archive("InfoPanel.Loose")).unwrap();
    play(&wiring, |window, _| {
        until(window, "no note", |state| !state.plugins.notes.is_empty());
        ask(window, &scratch, PluginRequest::Import { zip: zip.clone() });
        shown(window, "The plugin was not imported");
    });
    assert_eq!(fs::read(&dll).unwrap(), b"kept");
}

/// Nothing is read in a folder not judged yet: the mark in one that others can write
/// does not become a question to the user.
#[test]
fn a_folder_that_others_can_write_is_refused_before_its_mark_is_read() {
    let _turn = alone();
    let scratch = Scratch::new();
    let system = FakeSystem::new();
    let request = install(&system, archive("InfoPanel.Loose"), None);
    let mut wiring = program(&scratch, &system, &[]);
    let external = protect(&scratch, &mut wiring);
    fs::create_dir_all(external.join("InfoPanel.Loose")).unwrap();
    fs::write(external.join("InfoPanel.Loose/.hub"), "someone/else").unwrap();
    play(&wiring, |window, _| {
        until(window, "no note", |state| !state.plugins.notes.is_empty());
        ask(window, &scratch, request.clone());
        shown(window, "Plugin not installed");
        assert_eq!(
            window.query_all_by_label_contains("would replace").count(),
            0
        );
    });
    assert!(!library(&external, "InfoPanel.Loose").exists());
}
