//! The About page (`AboutPage.xaml`): version, license, credits. Nearest:
//! `the_user_guide_opens_in_the_browser` (`navigation.rs`), about another page.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use ip_ui::Page;

#[test]
fn the_license_and_the_authors_of_the_original_stay() {
    let dir = TempDir::new();
    let mut state = state(&dir, &["One"]);
    state.version = "0.9.0".to_owned();
    let mut ui = on_page(state, Page::About, Fake::default());
    for text in [
        "InfoPanel v0.9.0",
        "GNU General Public License v3.0. Copyright © 2024 Habib Rehman.",
        "fork",
        "emaspa",
        "F3NN3X",
        "Licenses",
        "eframe",
        "skia-safe",
        "LibreHardwareMonitor",
    ] {
        assert!(says(&ui, text), "{text}");
    }
    click(&mut ui, "Original project");
    click(&mut ui, "This fork");
    let links = [
        "https://github.com/habibrehmansg/infopanel",
        "https://github.com/step325/infopanel-1",
    ];
    assert_eq!(ui.state().backend().opened_links, links);
}
