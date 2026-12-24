//! The page of the USB panels: one component for the eight families
//! (`UsbPanelsPage.xaml`), what every panel has. Nearest: `the_menu_changes_page` (`navigation.rs`), which only
//! opens pages and prepares no panel.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};
use ip_model::{BeadaPanelModel, LcdRotation, TuringPanelModel};
use ip_ui::{Change, PanelFamily, PanelKey, PanelProblem, PanelStatus, Request};

#[test]
fn the_switch_of_a_family_is_saved_and_shows_the_search() {
    let dir = TempDir::new();
    let mut ui = panels_page(&dir, |_| {});
    for title in [
        "BeadaPanel Displays",
        "Turzx Displays",
        "Lian Li Displays",
        "Thermalright Displays",
        "Thermaltake / ASRock LCD",
        "Jungle Leopard / Hongtai",
        "Jonsbo",
        "VMAX Displays",
    ] {
        assert!(shows(&ui, title), "{title}");
    }
    assert!(!shows(&ui, "Discover Devices"));
    click(&mut ui, "Jonsbo");
    assert!(ui.state().state().settings.multi_device.jonsbo);
    assert_eq!(told(&ui), [Change::Settings]);
    click(&mut ui, "Discover Devices");
    let asked = [Request::Discover(PanelFamily::Jonsbo)];
    assert_eq!(ui.state().backend().requests, asked);
    let button = ui.get_by_role_and_label(Role::Button, "Discover Devices");
    assert!(
        button.accesskit_node().is_disabled(),
        "one search at a time"
    );
    ui.state_mut()
        .state_mut()
        .found_panels(PanelFamily::Jonsbo, Vec::new());
    ui.run();
    let button = ui.get_by_role_and_label(Role::Button, "Discover Devices");
    assert!(!button.accesskit_node().is_disabled());
}

#[test]
fn a_failed_search_is_told_and_can_be_repeated() {
    let dir = TempDir::new();
    let mut ui = panels_page(&dir, |state| state.settings.multi_device.beada = true);
    click(&mut ui, "Discover Devices");
    ui.state_mut()
        .state_mut()
        .discovery_failed(PanelFamily::Beada, "access denied");
    ui.run();
    assert!(says(&ui, "access denied"));
    click(&mut ui, "Discover Devices");
    assert_eq!(ui.state().backend().requests.len(), 2);
}

#[test]
fn a_panel_shows_name_place_size_and_state() {
    let dir = TempDir::new();
    let mut ui = panels_page(&dir, |state| {
        let beada = device(BeadaPanelModel::Model5, r"USB\BEADA\1", "Port_1");
        state.settings.devices.beada.push(beada);
        state.settings.multi_device.beada = true;
    });
    let name = "BeadaPanel Model Model5";
    assert!(shows(&ui, name), "the name the program gives");
    assert!(shows(&ui, r"USB\BEADA\1 - Port_1"));
    assert!(shows(&ui, "Dimensions: 1920×480"));
    assert!(!says(&ui, "Display is not running"), "it is not enabled");
    click(&mut ui, "Enabled");
    assert!(shows(
        &ui,
        "Display is not running. Check your USB connection and try again."
    ));
    let key = PanelKey::new(PanelFamily::Beada, r"USB\BEADA\1", "Port_1");
    let running = PanelStatus {
        running: true,
        frames_per_second: 29,
        frame_time_ms: 12,
        firmware: Some("7".to_owned()),
        details: Some("answered 87AD".to_owned()),
        problem: None,
    };
    ui.state_mut()
        .state_mut()
        .panels
        .status
        .insert(key.clone(), running);
    ui.run();
    assert!(shows(&ui, "Panel is running: 29 FPS @ 12ms"));
    assert!(
        !says(&ui, "answered 87AD"),
        "not before the pointer is there"
    );
    ui.get_by_label(name).hover();
    ui.run();
    ui.run();
    assert!(says(&ui, "answered 87AD"), "what the panel said of itself");
    assert!(shows(&ui, "Dimensions: 1920×480 | Firmware: v7"));
    let failed = PanelStatus {
        problem: Some(PanelProblem::Busy),
        ..PanelStatus::default()
    };
    ui.state_mut().state_mut().panels.status.insert(key, failed);
    ui.run();
    assert!(says(
        &ui,
        "Another session of the program is using this panel."
    ));
}

#[test]
fn every_problem_of_a_panel_has_a_sentence() {
    for (problem, part) in [
        (PanelProblem::NotFound, "not found"),
        (PanelProblem::Ambiguous, "choose it again"),
        (PanelProblem::Busy, "using this panel"),
        (PanelProblem::OtherFamily, "another family"),
        (PanelProblem::NoVideoInterface, "driver"),
        (PanelProblem::Unfinished, "plug it in again"),
        (PanelProblem::Other("cable".to_owned()), "cable"),
    ] {
        let sentence = problem.to_string();
        assert!(sentence.contains(part), "{sentence}");
    }
}

#[test]
fn profile_rotation_enable_and_removal_write_the_device() {
    let dir = TempDir::new();
    let mut ui = panels_page(&dir, |state| {
        let turing = device(TuringPanelModel::Usb88Inch, "T1", "a");
        state.settings.devices.turing.push(turing);
        state.settings.multi_device.turing = true;
    });
    choose(&mut ui, "Profile", "Two");
    choose(&mut ui, "Rotation", "Rotate 90°");
    click(&mut ui, "Enabled");
    let base = devices(&ui).turing[0].known().unwrap().base.clone();
    assert_eq!(base.profile_guid, guid(2));
    assert_eq!(base.rotation, LcdRotation::Rotate90);
    assert!(base.enabled);
    assert!(told(&ui).contains(&Change::Settings));
    click(&mut ui, "Remove Device");
    assert!(devices(&ui).turing.is_empty());
}
