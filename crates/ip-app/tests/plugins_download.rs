//! What a download from the catalogue installs. The nearest tests are those of
//! `plugins_added.rs`, which is near the limit of lines.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;
mod plugin_bench;
mod windows_fake;

use std::fs;

use common::Scratch;
use egui_kittest::kittest::Queryable;
use ip_plugins::{Registry, parse_releases};
use ip_ui::{Page, PluginRequest};
use plugin_bench::{CLOCK_REPO, FakeSystem, alone, archive, ask, program, protect};
use windows_fake::{play, until};

/// Two folders marked as the plugin of the catalogue: one is taken for the installed
/// one, and the archive installs the other, which is judged too before it is written.
#[test]
fn the_folder_a_downloaded_archive_installs_is_judged_before_it_is_written() {
    let _turn = alone();
    let scratch = Scratch::new();
    let system = FakeSystem::new();
    let bytes = archive("InfoPanel.Loose");
    let size = bytes.len();
    system.publish(bytes);
    let mut wiring = program(&scratch, &system, &[]);
    let external = protect(&scratch, &mut wiring);
    for name in ["InfoPanel.Aaa", "InfoPanel.Loose"] {
        fs::create_dir_all(external.join(name)).unwrap();
        fs::write(external.join(name).join(".hub"), CLOCK_REPO).unwrap();
    }
    let registry = format!(r#"{{"plugins":[{{"repo":"{CLOCK_REPO}","name":"Clock"}}]}}"#);
    let registry = Registry::parse(registry.as_bytes()).unwrap();
    let release = format!(
        r#"[{{"tag_name":"v2.0.0","assets":[{{"name":"InfoPanel.Clock.zip","size":{size},
        "browser_download_url":"https://github.com/{CLOCK_REPO}/releases/download/v2/x.zip"}}]}}]"#
    );
    let request = PluginRequest::Install {
        entry: Box::new(registry.entries()[0].clone()),
        release: Box::new(parse_releases(release.as_bytes()).unwrap().remove(0)),
        replace: None,
    };
    play(&wiring, |window, _| {
        until(window, "no note", |state| !state.plugins.notes.is_empty());
        ask(window, &scratch, request.clone());
        window.state_mut().state_mut().go_to(Page::Plugins);
        let started = std::time::Instant::now();
        while window
            .query_all_by_label_contains("Plugin not installed")
            .count()
            == 0
        {
            assert!(started.elapsed().as_secs() < 10, "installed");
            windows_fake::frame(window);
        }
    });
    assert!(
        !external
            .join("InfoPanel.Loose/InfoPanel.Loose.dll")
            .exists()
    );
}
