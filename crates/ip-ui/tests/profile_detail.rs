//! The properties of the selected profile.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::{Fake, TempDir, choose, click, click_last, detail, first, guid, names, on_page};
use common::{enter_and_leave, saved_names, says, shows, state, told, write, write_number};
use ip_model::Profile;
use ip_ui::{Change, Page};

#[test]
fn the_properties_open_with_a_card_and_close() {
    let dir = TempDir::new();
    let mut ui = on_page(state(&dir, &["One"]), Page::Profiles, Fake::default());
    assert!(says(&ui, "Select a profile to change its size"));
    click(&mut ui, "One");
    for control in [
        "General",
        "Name",
        "Appearance",
        "Rendering",
        "Save",
        "Revert",
    ] {
        assert!(shows(&ui, control), "{control}");
    }
    click(&mut ui, "Close Panel");
    assert!(!shows(&ui, "Revert"));
}

#[test]
fn deleting_the_open_profile_closes_its_properties() {
    let dir = TempDir::new();
    let mut ui = detail(state(&dir, &["One", "Two"]), Fake::default());
    click(&mut ui, "Delete");
    click_last(&mut ui, "Delete");
    assert!(!shows(&ui, "Revert"));
}

#[test]
fn an_edit_is_live_and_saved_only_on_save() {
    let dir = TempDir::new();
    let mut ui = detail(state(&dir, &["One"]), Fake::default());
    write(&mut ui, "Name", "Desk");
    assert_eq!(first(&ui).name, "Desk");
    assert!(told(&ui).contains(&Change::Profile(guid(1))));
    assert_eq!(saved_names(ui.state().state()), ["One"]);
    click(&mut ui, "Save");
    assert_eq!(saved_names(ui.state().state()), ["Desk"]);
    assert!(shows(&ui, "Profile Saved"));
}

#[test]
fn revert_takes_the_saved_values_back() {
    let dir = TempDir::new();
    let mut ui = detail(state(&dir, &["One"]), Fake::default());
    write(&mut ui, "Name", "Desk");
    click(&mut ui, "Revert");
    assert_eq!(names(ui.state().state()), ["One"]);
}

#[test]
fn a_name_stops_at_25_characters() {
    let dir = TempDir::new();
    let mut ui = detail(state(&dir, &["One"]), Fake::default());
    write(&mut ui, "Name", "abcdefghijklmnopqrstuvwxyz0123");
    assert_eq!(first(&ui).name, "abcdefghijklmnopqrstuvwxy");
}

#[test]
fn every_checkbox_changes_its_property() {
    type Flag = fn(&Profile) -> bool;
    let boxes: [(&str, Flag); 5] = [
        ("Strict window matching", |p| p.strict_window_matching),
        ("Topmost", |p| p.topmost),
        ("Drag", |p| p.drag),
        ("Resize", |p| p.resize),
        ("Show Panel Overlay", |p| p.show_fps),
    ];
    let dir = TempDir::new();
    let mut ui = detail(state(&dir, &["One"]), Fake::default());
    for (label, value) in boxes {
        let before = value(first(&ui));
        click(&mut ui, label);
        assert_eq!(value(first(&ui)), !before, "{label}");
    }
}

/// The GPU drawing is put off (`PIANO.md`): the box keeps the saved value and says so.
#[test]
fn the_opengl_box_is_off_and_says_why() {
    let dir = TempDir::new();
    let mut ui = detail(state(&dir, &["One"]), Fake::default());
    assert!(says(&ui, "OpenGL drawing is not available"));
    click(&mut ui, "Use OpenGL (GPU) rendering");
    assert!(!first(&ui).open_gl);
}

#[test]
fn colors_are_typed_as_text_and_a_wrong_one_is_left_out() {
    let dir = TempDir::new();
    let mut ui = detail(state(&dir, &["One"]), Fake::default());
    write(&mut ui, "Background Color", "#80102030");
    assert_eq!(first(&ui).background_color, "#80102030");
    write(&mut ui, "Default Text Color", "red");
    assert_eq!(first(&ui).color, "#FF000000");
    write(&mut ui, "Default Text Color", "abcdef");
    assert_eq!(first(&ui).color, "#FFABCDEF");
}

#[test]
fn the_font_is_chosen_from_those_installed() {
    let dir = TempDir::new();
    let mut ui = detail(state(&dir, &["One"]), Fake::default());
    choose(&mut ui, "Default Font Family", "Consolas");
    assert_eq!(first(&ui).font, "Consolas");
}

#[test]
fn looking_at_the_properties_changes_nothing_even_out_of_the_limits() {
    let dir = TempDir::new();
    let mut state = state(&dir, &["One"]);
    let ip_model::Listed::Known(profile) = &mut state.profiles.profiles[0] else {
        panic!("a known profile");
    };
    profile.name = "A name longer than the box allows".to_owned();
    profile.width = 20_000;
    profile.height = -5;
    profile.font_scale = 1.333_333;
    profile.font = "Not installed here".to_owned();
    profile.background_color = "#nonsense".to_owned();
    let before = profile.clone();
    let mut ui = on_page(state, Page::Profiles, Fake::default());
    click(&mut ui, "A name longer than the box allows");
    ui.run_steps(3);
    // Nor does a click into a number and out of it.
    for field in ["Width", "Height", "Default Font Size", "Global Font Scale"] {
        enter_and_leave(&mut ui, field);
    }
    assert_eq!(first(&ui), &before);
    assert!(told(&ui).is_empty());
}

#[test]
fn the_sizes_and_the_font_scale_keep_the_limits_of_the_original() {
    let dir = TempDir::new();
    let mut ui = detail(state(&dir, &["One"]), Fake::default());
    let before = first(&ui).clone();
    // A size or a font of zero or less is not taken (`Models/Profile.cs`, the setters).
    for typed in ["-3", "0"] {
        write_number(&mut ui, "Height", typed);
        write_number(&mut ui, "Default Font Size", typed);
    }
    write_number(&mut ui, "Width", "20000");
    write_number(&mut ui, "Width", "0");
    write_number(&mut ui, "Global Font Scale", "1,5");
    assert_eq!(first(&ui).font_scale, 1.5, "a comma too");
    write_number(&mut ui, "Global Font Scale", "50");
    let profile = first(&ui);
    assert_eq!((profile.width, profile.height), (10_000, before.height));
    assert_eq!(profile.font_size, before.font_size);
    assert_eq!(profile.font_scale, 10.0);
}
