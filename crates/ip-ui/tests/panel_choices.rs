//! What a search cannot settle alone: two panels under one name, an entry that is shown
//! elsewhere, a wrong driver. Nearest: `one_scan_gives_a_saved_panel_to_one_device_only`
//! (`panel_discovery.rs`), about the matching rules.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use ip_model::{ThermalrightPanelModel, TuringPanelModel, VmaxPanelModel};
use ip_ui::{AppState, FoundPanel, NoticeKind, PanelFamily};

fn fresh(dir: &TempDir) -> AppState {
    state(dir, &["One", "Two"])
}

fn bridge(id: &str, location: &str) -> FoundPanel {
    FoundPanel {
        names: vec![id.to_owned(), r"USB\VID_345F&PID_9132\".to_owned()],
        ..found(id, location, "Vmax46Inch")
    }
}

#[test]
fn a_name_shared_by_two_bridges_is_left_to_the_user() {
    let dir = TempDir::new();
    let mut ui = panels_page(&dir, |state| {
        let saved = device(VmaxPanelModel::Vmax46Inch, r"USB\VID_345F&PID_9132\", "");
        state.settings.devices.vmax.push(saved);
        state.settings.multi_device.vmax = true;
        let both = vec![bridge("MI_00&A", "p1"), bridge("MI_00&B", "p2")];
        state.found_panels(PanelFamily::Vmax, both);
    });
    assert_eq!(devices(&ui).vmax.len(), 1, "nothing is taken on a guess");
    assert!(says(&ui, "Several panels answer to"));
    click(&mut ui, "Use MI_00&B (p2)");
    let ids: Vec<_> = devices(&ui)
        .vmax
        .iter()
        .map(|d| d.known().unwrap().base.device_id.clone())
        .collect();
    assert_eq!(ids, ["MI_00&B", "MI_00&A"], "the other one is new");
    assert!(!says(&ui, "Several panels answer to"));
}

/// The entry the question is about is gone: what the search found is not lost.
#[test]
fn removing_the_entry_of_a_question_adds_what_was_found() {
    let dir = TempDir::new();
    let mut ui = panels_page(&dir, |state| {
        let saved = device(VmaxPanelModel::Vmax46Inch, r"USB\VID_345F&PID_9132\", "");
        state.settings.devices.vmax.push(saved);
        state.settings.multi_device.vmax = true;
        let both = vec![bridge("MI_00&A", "p1"), bridge("MI_00&B", "p2")];
        state.found_panels(PanelFamily::Vmax, both);
    });
    click(&mut ui, "Remove Device");
    assert!(!says(&ui, "Several panels answer to"));
    let ids: Vec<_> = devices(&ui)
        .vmax
        .iter()
        .map(|d| d.known().unwrap().base.device_id.clone())
        .collect();
    assert_eq!(ids, ["MI_00&A", "MI_00&B"]);
}

/// The bridge another entry names by its interface is not offered to the shared name.
#[test]
fn a_bridge_saved_by_its_own_name_is_not_offered_to_another_entry() {
    let dir = TempDir::new();
    let mut state = fresh(&dir);
    for id in ["MI_00&B", r"USB\VID_345F&PID_9132\"] {
        let saved = device(VmaxPanelModel::Vmax46Inch, id, "");
        state.settings.devices.vmax.push(saved);
    }
    let both = vec![bridge("MI_00&A", "p1"), bridge("MI_00&B", "p2")];
    state.found_panels(PanelFamily::Vmax, both);
    let places: Vec<_> = state
        .settings
        .devices
        .vmax
        .iter()
        .map(|d| d.known().unwrap().base.device_location.clone())
        .collect();
    assert_eq!(places, ["p2", "p1"], "one bridge each, and no question");
}

/// A name of one listed bridge is that bridge (`Ms9132Found::is`).
#[test]
fn a_bridge_saved_by_another_of_its_names_is_not_added_again() {
    let dir = TempDir::new();
    let mut state = fresh(&dir);
    state.found_panels(PanelFamily::Jonsbo, vec![found("serial", "p1", "DS339")]);
    let renamed = FoundPanel {
        names: vec!["MI_00".to_owned(), "serial".to_owned()],
        ..found("MI_00", "p1", "DS339")
    };
    state.found_panels(PanelFamily::Jonsbo, vec![renamed]);
    assert_eq!(state.settings.devices.jonsbo.len(), 1);
}

#[test]
fn a_turing_entry_that_is_a_lian_li_panel_is_not_shown() {
    let dir = TempDir::new();
    let ui = panels_page(&dir, |state| {
        for id in [r"USB\VID_1CBE&PID_A088\1", r"USB\VID_1CBE&PID_0088\2"] {
            let panel = device(TuringPanelModel::Usb88Inch, id, "p");
            state.settings.devices.turing.push(panel);
        }
        state.settings.multi_device.turing = true;
    });
    assert!(!says(&ui, "PID_A088"));
    assert!(says(&ui, "PID_0088"));
}

#[test]
fn a_thermalright_with_the_wrong_driver_is_told_about() {
    let dir = TempDir::new();
    let mut state = fresh(&dir);
    let wrong = FoundPanel {
        driver_issue: Some("HidUsb".to_owned()),
        ..found("R", "p", ThermalrightPanelModel::Unidentified.as_xml())
    };
    state.found_panels(PanelFamily::Thermalright, vec![wrong]);
    let notice = &state.pending_notices()[0];
    assert_eq!(
        (notice.kind, notice.title.as_str()),
        (NoticeKind::Error, "Wrong USB Driver")
    );
    assert!(notice.message.contains("HidUsb") && notice.message.contains("Zadig"));
}
