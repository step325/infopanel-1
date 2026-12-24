//! The notes of the releases in the catalogue. Nearest:
//! `the_releases_of_a_plugin_are_asked_before_installing_it` (`plugin_catalog.rs`), which
//! prepares one release only, in a file near the limit of lines.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use ip_plugins::Release;

/// `latest_release` skips a test release: the notes are those of what is installed.
#[test]
fn the_notes_shown_are_those_of_the_release_that_is_installed() {
    let dir = TempDir::new();
    let mut ui = discover(&dir, Vec::new());
    choose(&mut ui, "Category", "Utilities");
    click(&mut ui, "Show releases");
    let noted = |version: &str, notes: &str| Release {
        changelog: notes.to_owned(),
        ..release(version)
    };
    let beta = Release {
        prerelease: true,
        ..noted("3.0.0-beta", "BETA NOTES")
    };
    let all = vec![beta, noted("2.0.0", "STABLE NOTES")];
    ui.state_mut()
        .state_mut()
        .releases_loaded(&clock().repo, Ok(all));
    ui.run();
    click(&mut ui, "What's New");
    assert!(says(&ui, "STABLE NOTES") && !says(&ui, "BETA NOTES"));
    click(&mut ui, "Previous Releases");
    assert!(shows(&ui, "3.0.0-beta (pre-release), Dec 1, 2024"));
    assert!(says(&ui, "BETA NOTES"));
}

/// P08-52: each release says when it was published, the day alone; a text that is no
/// date is shown as it came.
#[test]
fn every_release_shows_the_day_it_was_published() {
    let dir = TempDir::new();
    let mut ui = discover(&dir, Vec::new());
    choose(&mut ui, "Category", "Utilities");
    click(&mut ui, "Show releases");
    let dated = |version: &str, when: &str| Release {
        published_at: when.to_owned(),
        ..release(version)
    };
    let all = vec![
        dated("3.0.0", "2026-12-05T23:30:00Z"),
        dated("2.0.0", "2025-01-31T08:00:00Z"),
        dated("1.0.0", "not a date"),
    ];
    ui.state_mut()
        .state_mut()
        .releases_loaded(&clock().repo, Ok(all));
    ui.run();
    assert!(shows(&ui, "Latest version 3.0.0, Dec 5, 2026"));
    click(&mut ui, "Previous Releases");
    assert!(shows(&ui, "2.0.0, Jan 31, 2025"));
    assert!(shows(&ui, "1.0.0, not a date"));
}
