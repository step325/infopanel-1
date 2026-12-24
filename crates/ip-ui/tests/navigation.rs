//! The side menu, the home page, the warnings.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use std::fs;

use common::{Fake, TempDir, click, click_last, harness, menu, on_page, says, shows, state, told};
use egui_kittest::kittest::Queryable;
use ip_ui::{Change, GUIDE_URL, Page, Warning};

#[test]
fn the_menu_changes_page() {
    let dir = TempDir::new();
    let mut ui = harness(state(&dir, &["One"]), Fake::default());
    assert!(shows(&ui, "Welcome to InfoPanel."));
    menu(&mut ui, "Settings");
    assert_eq!(ui.state().state().page(), Page::Settings);
    assert!(shows(&ui, "Run on startup"));
    menu(&mut ui, "Profiles");
    assert!(shows(&ui, "New Profile"));
    for (entry, page, holds) in [
        ("Updates", Page::Updates, "Check for updates"),
        ("Plugins", Page::Plugins, "Import Plugin"),
        ("USB Panels", Page::UsbPanels, "VMAX Displays"),
        ("Logs", Page::Logs, "Refresh"),
        ("About", Page::About, "Licenses"),
    ] {
        menu(&mut ui, entry);
        assert_eq!(ui.state().state().page(), page);
        assert!(shows(&ui, holds), "{entry}");
    }
}

#[test]
fn there_is_no_account_page() {
    let dir = TempDir::new();
    let ui = harness(state(&dir, &["One"]), Fake::default());
    assert!(!says(&ui, "Account"));
}

#[test]
fn the_home_cards_lead_to_their_pages() {
    let dir = TempDir::new();
    let mut ui = harness(state(&dir, &["One"]), Fake::default());
    click_last(&mut ui, "Profiles");
    assert_eq!(ui.state().state().page(), Page::Profiles);
    menu(&mut ui, "Home");
    click_last(&mut ui, "Settings");
    assert_eq!(ui.state().state().page(), Page::Settings);
}

#[test]
fn the_user_guide_opens_in_the_browser() {
    let dir = TempDir::new();
    let mut ui = harness(state(&dir, &["One"]), Fake::default());
    click(&mut ui, "User Guide");
    assert_eq!(ui.state().backend().opened_links, [GUIDE_URL]);
}

#[test]
fn closing_the_menu_is_remembered() {
    let dir = TempDir::new();
    let mut ui = harness(state(&dir, &["One"]), Fake::default());
    click(&mut ui, "«");
    assert!(!ui.state().state().settings.ui.is_pane_open);
    assert_eq!(told(&ui), [Change::Settings]);
    // Still navigable when closed: short names stay.
    click(&mut ui, "Se");
    assert_eq!(ui.state().state().page(), Page::Settings);
}

#[test]
fn a_damaged_list_is_dismissed_only_when_the_user_says_so() {
    let dir = TempDir::new();
    let mut state = state(&dir, &["One"]);
    let copy = state
        .store
        .dir()
        .profile_list()
        .with_extension("xml.corrupt-1");
    fs::write(&copy, b"not xml").unwrap();
    state.warn(Warning::DamagedList(copy.clone()));
    let mut ui = on_page(state, Page::Home, Fake::default());
    assert!(says(&ui, "A damaged copy of the profile list is kept at"));
    click(&mut ui, "Keep it");
    assert!(copy.exists());
    ui.state_mut()
        .state_mut()
        .warn(Warning::DamagedList(copy.clone()));
    ui.run();
    click(&mut ui, "Dismiss it");
    assert!(!copy.exists());
}

#[test]
fn warnings_are_shown_one_after_the_other() {
    let dir = TempDir::new();
    let mut state = state(&dir, &["One"]);
    for file in ["settings", "profile list"] {
        state.warn(Warning::Restored {
            file: file.to_owned(),
            damaged: None,
        });
    }
    let mut ui = harness(state, Fake::default());
    assert!(says(&ui, "The settings file"));
    click(&mut ui, "OK");
    assert!(says(&ui, "The profile list file"));
    click(&mut ui, "OK");
    assert!(ui.query_by_label("OK").is_none());
    // The task of the start with Windows was removed by the program.
    let why = Warning::StartupRemoved("others can write in it".to_owned());
    ui.state_mut().state_mut().warn(why);
    ui.run();
    assert!(says(
        &ui,
        "no longer starts with Windows. others can write in it"
    ));
    click(&mut ui, "OK");
}

#[test]
fn a_notice_leaves_after_its_time() {
    let dir = TempDir::new();
    let mut state = state(&dir, &["One"]);
    state.notify(ip_ui::Notice::success("Done", "all of it"));
    let mut ui = harness(state, Fake::default());
    assert!(shows(&ui, "all of it"));
    // The time of the test is that of the frames, not of the clock.
    ui.input_mut().time = Some(100.0);
    ui.run_steps(2);
    assert!(!shows(&ui, "all of it"));
}
