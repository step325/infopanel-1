//! The updates page and the notice of a new version (`UpdatesPage.xaml`,
//! `UpdateChecker.cs`), over the releases of the fork. Nearest:
//! `a_notice_leaves_after_its_time` (`navigation.rs`), which has no releases.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};
use ip_plugins::Release;
use ip_ui::{AppState, NoticeKind, Page, RELEASES_URL, Request};

fn release(version: &str, notes: &str) -> Release {
    Release {
        tag: format!("v{version}"),
        version: version.to_owned(),
        published_at: String::new(),
        changelog: notes.to_owned(),
        prerelease: false,
        asset: None,
    }
}

fn running(dir: &TempDir, version: &str) -> AppState {
    let mut state = state(dir, &["One"]);
    state.version = version.to_owned();
    state
}

/// Latest, current and whether it is newer: observed with `tools/oracle/ui-pages`, but
/// for `1.0.0` after `1.0`, which the original offers again after every install.
#[test]
fn a_version_is_newer_as_the_original_tells_it() {
    let dir = TempDir::new();
    for (latest, current, newer) in [
        ("1.4.0", "1.3.9", true),
        ("v1.4.0", "1.4.0", false),
        ("1.4.0", "1.4.0-preview.1", true),
        ("1.4.0-preview.1", "1.4.0", false),
        ("1.4.0-preview.2", "1.4.0-preview.1", false),
        ("1.5.0-preview.1", "1.4.0", true),
        ("vv2.0", "1.0", true),
        ("1.0.0", "1.0", false),
        ("1.0", "1.0.0", false),
        ("1.10.0", "1.9.0", true),
        ("nightly", "1.0.0", false),
        ("1", "0.9.0", false),
        ("V2.0.0", "1.0.0", false),
        ("1.2.3.4", "1.2.3.3", true),
    ] {
        let mut state = running(&dir, current);
        state.updates_checked(Ok(vec![release(latest, "")]));
        let found = state.available_update().is_some();
        assert_eq!(found, newer, "{latest} after {current}");
    }
}

#[test]
fn a_new_version_is_told_once() {
    let dir = TempDir::new();
    let mut state = running(&dir, "1.0.0");
    state.check_updates();
    state.check_updates();
    assert_eq!(state.take_requests(), [Request::CheckUpdates]);
    for _ in 0..2 {
        state.updates_checked(Ok(vec![release("1.1.0", "")]));
    }
    assert_eq!(state.available_update(), Some("1.1.0"));
    let [notice] = state.pending_notices() else {
        panic!("{:?}", state.pending_notices());
    };
    assert_eq!(notice.kind, NoticeKind::Info);
    assert_eq!(notice.title, "InfoPanel Update Available");
    assert_eq!(notice.message, "Version 1.1.0 is ready to download.");
}

#[test]
fn the_page_checks_and_links_to_the_releases_of_the_fork() {
    let dir = TempDir::new();
    let mut ui = on_page(running(&dir, "1.0.0"), Page::Updates, Fake::default());
    assert!(shows(&ui, "You are using InfoPanel v1.0.0"));
    assert!(!says(&ui, "latest version"), "nothing was checked");
    click(&mut ui, "Check for updates");
    assert_eq!(ui.state().backend().requests, [Request::CheckUpdates]);
    let button = ui.get_by_role_and_label(Role::Button, "Check for updates");
    assert!(button.accesskit_node().is_disabled());
    let notes = "## Summary\nA short one.\n---\n## Added\n- a thing";
    let found = vec![release("1.1.0", notes), release("1.0.0", "- the first")];
    ui.state_mut().state_mut().updates_checked(Ok(found));
    ui.run();
    assert!(shows(&ui, "Version 1.1.0 is available."));
    for text in ["v1.1.0", "A short one.", "Added", "v1.0.0", "the first"] {
        assert!(says(&ui, text), "{text}");
    }
    click(&mut ui, "View release");
    assert_eq!(ui.state().backend().opened_links, [RELEASES_URL]);
    assert_eq!(
        RELEASES_URL,
        "https://github.com/step325/infopanel-1/releases"
    );
}

/// The original says there is no update when the check failed, and leaves the button
/// off after a failed one at startup.
#[test]
fn a_failed_check_is_not_taken_for_no_update() {
    let dir = TempDir::new();
    let mut state = running(&dir, "1.0.0");
    state.check_updates();
    state.updates_checked(Err("no network".to_owned()));
    let mut ui = on_page(state, Page::Updates, Fake::default());
    assert!(shows(&ui, "Could not check for updates: no network"));
    assert!(!says(&ui, "latest version"));
    click(&mut ui, "Check for updates");
    ui.state_mut()
        .state_mut()
        .updates_checked(Ok(vec![release("1.0.0", "")]));
    ui.run();
    assert!(says(&ui, "You are using the latest version."));
    assert!(!shows(&ui, "View release"));
}
