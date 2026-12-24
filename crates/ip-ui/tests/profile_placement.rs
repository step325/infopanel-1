//! The monitor, the window and the programs of a profile.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::{Fake, TempDir, Ui, choose, click, click_last, detail, first, says, shows, state};
use common::{guid, told, write, write_number};

#[test]
fn choosing_a_monitor_puts_the_window_in_its_corner() {
    let dir = TempDir::new();
    let mut state = state(&dir, &["One"]);
    state.select(guid(1));
    let mut ui = detail(state, Fake::default());
    write_position(&mut ui);
    choose(&mut ui, "Display", "DISPLAY2  800x480 @ 1920,0");
    let profile = first(&ui);
    let target = profile.target_window.as_ref().unwrap();
    assert_eq!(target.device_name.as_deref(), Some(r"\\.\DISPLAY2"));
    assert_eq!((profile.window_x, profile.window_y), (0, 0));
}

fn write_position(ui: &mut Ui) {
    write_number(ui, "X", "1");
    assert_eq!(first(ui).window_x, 1);
}

#[test]
fn fill_screen_takes_the_size_of_the_monitor_of_the_window() {
    let dir = TempDir::new();
    let mut ui = detail(state(&dir, &["One"]), Fake::default());
    choose(&mut ui, "Display", "DISPLAY2  800x480 @ 1920,0");
    write_position(&mut ui);
    click(&mut ui, "Fill screen");
    let profile = first(&ui);
    assert_eq!((profile.width, profile.height), (800, 480));
    assert_eq!((profile.window_x, profile.window_y), (0, 0));
}

#[test]
fn resetting_the_position_goes_to_the_primary_monitor() {
    let dir = TempDir::new();
    let mut ui = detail(state(&dir, &["One"]), Fake::default());
    choose(&mut ui, "Display", "DISPLAY2  800x480 @ 1920,0");
    write_position(&mut ui);
    click(&mut ui, "Reset window position");
    let profile = first(&ui);
    let target = profile.target_window.as_ref().unwrap();
    assert_eq!((target.x, target.width), (0, 1920));
    assert_eq!(profile.window_x, 0);
}

#[test]
fn a_process_is_added_to_the_triggers_from_the_list() {
    let dir = TempDir::new();
    let mut ui = detail(state(&dir, &["One"]), Fake::default());
    write(&mut ui, "Trigger apps", "  game.exe  ");
    click(&mut ui, "Select from list...");
    write(&mut ui, "Filter...", "  ST ");
    assert!(shows(&ui, "steam"));
    assert!(!shows(&ui, "chrome"));
    click(&mut ui, "steam");
    click_last(&mut ui, "OK");
    // As `AppendTriggerProcessName` does: see tools/oracle/ui-profiles.
    assert_eq!(
        first(&ui).trigger_process_names.as_deref(),
        Some("game.exe, steam")
    );
    assert!(says(&ui, "Added 'steam' to One."));
}

#[test]
fn an_empty_trigger_box_stays_absent() {
    let dir = TempDir::new();
    let mut ui = detail(state(&dir, &["One"]), Fake::default());
    click(&mut ui, "Select from list...");
    click_last(&mut ui, "Cancel");
    assert_eq!(first(&ui).trigger_process_names, None);
    assert!(told(&ui).is_empty());
}

/// Nearest: `every_checkbox_changes_its_property` (profile_detail.rs), on an active
/// profile. The groups are those of `ProfilesPage.xaml:238,327,549`.
#[test]
fn the_window_of_a_profile_switched_off_is_not_changed() {
    let dir = TempDir::new();
    let mut state = state(&dir, &["One"]);
    if let ip_model::Listed::Known(profile) = &mut state.profiles.profiles[0] {
        profile.active = false;
    }
    let mut ui = detail(state, Fake::default());
    let before = first(&ui).clone();
    for control in [
        "Strict window matching",
        "Topmost",
        "Drag",
        "Resize",
        "Fill screen",
        "Reset window position",
        "Use OpenGL (GPU) rendering",
    ] {
        click(&mut ui, control);
    }
    write_number(&mut ui, "Width", "123");
    write_number(&mut ui, "X", "45");
    assert_eq!(first(&ui), &before);
    // These stay usable, as there.
    click(&mut ui, "Show Panel Overlay");
    write(&mut ui, "Name", "Desk");
    assert!(first(&ui).show_fps);
    assert_eq!(first(&ui).name, "Desk");
}
