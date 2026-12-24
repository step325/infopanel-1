//! What a search adds to the saved panels (`UsbPanelsPage.xaml.cs`), without the window
//! but for the choice between two panels. The matching rules are those observed with
//! `tools/oracle/ui-pages`. Nearest: `a_panel_shows_name_place_size_and_state`
//! (`panels.rs`), which starts from saved panels and searches nothing.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use ip_model::{JlPanelModel, LcdRotation};
use ip_ui::{AppState, Change, FoundPanel, PanelFamily};

fn fresh(dir: &TempDir) -> AppState {
    state(dir, &["One", "Two"])
}

#[test]
fn a_new_panel_takes_the_first_profile_and_the_defaults_of_its_family() {
    let dir = TempDir::new();
    let mut state = fresh(&dir);
    let fast = FoundPanel {
        frame_rate: Some(45),
        ..found("J1", "COM3", "StripDisplay")
    };
    state.found_panels(
        PanelFamily::Jl,
        vec![fast, found("J2", "COM4", "ChillArc360")],
    );
    let jl: Vec<_> = state
        .settings
        .devices
        .jl
        .iter()
        .filter_map(|d| d.known())
        .collect();
    assert_eq!(jl[0].model, JlPanelModel::StripDisplay);
    assert_eq!(jl[0].options.target_frame_rate, 45);
    assert_eq!(jl[1].options.target_frame_rate, 30);
    assert_eq!(jl[0].base.profile_guid, guid(1));
    assert!(!jl[0].base.enabled);
    state.found_panels(PanelFamily::Jonsbo, vec![found("N", "a", "DS916")]);
    let jonsbo = state.settings.devices.jonsbo[0].known().unwrap();
    assert_eq!(jonsbo.options.target_frame_rate, 25);
    assert_eq!(jonsbo.base.rotation, LcdRotation::Rotate90);
    state.found_panels(PanelFamily::Thermalright, vec![found("R", "a", "LC9")]);
    let right = state.settings.devices.thermalright[0].known().unwrap();
    assert_eq!(right.options.stream.target_frame_rate, 15);
    assert_eq!(state.take_changes(), [Change::Settings]);
}

/// Saved id and place, found id and place; whether it is the same panel.
type Case = (&'static str, &'static str, &'static str, &'static str, bool);

#[test]
fn a_known_panel_is_recognised_as_the_original_does() {
    let thermalright: [Case; 6] = [
        ("A", "p1.h1", "A", "p1.h2", true),
        ("A", "p1.h1", "A", "p2.h1", true),
        ("A", "p1.h1", "a", "p1.h1", false),
        ("A", "p1.h1", "B", "p1.h1", false),
        (r"HID\A", "p1", r"HID\A", "p2", false),
        (r"HID\A", "p1.h1", r"HID\A", "p1.h2", true),
    ];
    let thermaltake: [Case; 3] = [
        ("A", "p1.h1", "A", "p1.h2", true),
        ("A", "p1.h1", "A", "p2.h1", false),
        ("A", "", "A", "p9", false),
    ];
    let jl: [Case; 2] = [("A", "p1", "A", "p2", true), ("A", "p1", "a", "p1", false)];
    let turing: [Case; 3] = [
        ("A", "p1", "a", "p2", true),
        ("abcSER1", "p1", "OTHER", "p1", false),
        ("", "", "", "", false),
    ];
    let vmax: [Case; 3] = [
        ("COM", "com3", "com", "COM3", true),
        ("A", "", "A", "p9", true),
        ("A", "p1", "A", "p2", false),
    ];
    let tables: [(PanelFamily, &str, &[Case]); 6] = [
        (PanelFamily::Thermalright, "LC9", &thermalright),
        (PanelFamily::Thermaltake, "ToughLiquid6Inch", &thermaltake),
        (PanelFamily::Jl, "ChillArc360", &jl),
        (PanelFamily::Jonsbo, "DS916", &jl),
        (PanelFamily::Turing, "REV_2INCH", &turing),
        (PanelFamily::Vmax, "Vmax46Inch", &vmax),
    ];
    let dir = TempDir::new();
    for (family, model, cases) in tables {
        for &(id, location, found_id, found_location, same) in cases {
            let mut state = fresh(&dir);
            state.found_panels(family, vec![found(id, location, model)]);
            state.found_panels(family, vec![found(found_id, found_location, model)]);
            let kept = count(&state, family);
            let expected = if same { 1 } else { 2 };
            assert_eq!(
                kept, expected,
                "{family:?} {id},{location} {found_id},{found_location}"
            );
        }
    }
}

fn count(state: &AppState, family: PanelFamily) -> usize {
    let devices = &state.settings.devices;
    match family {
        PanelFamily::Thermalright => devices.thermalright.len(),
        PanelFamily::Thermaltake => devices.thermaltake.len(),
        PanelFamily::Jl => devices.jl.len(),
        PanelFamily::Jonsbo => devices.jonsbo.len(),
        PanelFamily::Turing => devices.turing.len(),
        PanelFamily::Vmax => devices.vmax.len(),
        PanelFamily::Beada => devices.beada.len(),
        PanelFamily::LianLi => devices.lian_li.len(),
    }
}

#[test]
fn a_known_panel_takes_its_new_place_and_a_beada_is_known_by_its_serial() {
    let dir = TempDir::new();
    let mut state = fresh(&dir);
    let beada = |id: &str, location: &str| FoundPanel {
        serial: "SER1".to_owned(),
        ..found(id, location, "Model5")
    };
    state.found_panels(PanelFamily::Beada, vec![beada("abcSER1", "p1")]);
    state.found_panels(PanelFamily::Beada, vec![beada("OTHER", "p2")]);
    let devices = &state.settings.devices.beada;
    assert_eq!(devices.len(), 1);
    let base = &devices[0].known().unwrap().base;
    assert_eq!(
        (base.device_id.as_str(), base.device_location.as_str()),
        ("abcSER1", "p2")
    );
    let lian = |model| found(r"USB\VID_1CBE&PID_A088\1", "p", model);
    state.found_panels(PanelFamily::LianLi, vec![lian("UniversalScreen88Inch")]);
    state.found_panels(PanelFamily::LianLi, vec![lian("HydroShiftIILcd")]);
    let lian = state.settings.devices.lian_li[0].known().unwrap();
    assert_eq!(lian.model, ip_model::LianLiPanelModel::HydroShiftIILcd);
}

/// The C# gives the second twin the entry of the first, and never adds it.
#[test]
fn one_scan_gives_a_saved_panel_to_one_device_only() {
    let dir = TempDir::new();
    let mut state = fresh(&dir);
    state.found_panels(PanelFamily::Thermalright, vec![found("T", "p1", "LC9")]);
    let twins = vec![found("T", "p2", "LC9"), found("T", "p1", "LC9")];
    state.found_panels(PanelFamily::Thermalright, twins);
    let places: Vec<_> = state
        .settings
        .devices
        .thermalright
        .iter()
        .map(|d| d.known().unwrap().base.device_location.clone())
        .collect();
    assert_eq!(places, ["p1", "p2"]);
}
