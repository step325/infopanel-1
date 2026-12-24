//! The list of panels of a hotkey offers all eight families; the original offers four.
//! Nearest: `a_hotkey_is_added_once_everything_is_said` (`panel_hotkeys.rs`), with two.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::Key;
use ip_model::*;
use ip_ui::AppState;

fn one_of_each(state: &mut AppState) {
    let d = &mut state.settings.devices;
    d.beada.push(device(BeadaPanelModel::Model5, "B", "p"));
    d.turing.push(device(TuringPanelModel::Usb88Inch, "T", "p"));
    let lian = LianLiPanelModel::HydroShiftIILcd;
    d.lian_li.push(device(lian, "L", "p"));
    let right = ThermalrightPanelModel::Unidentified;
    d.thermalright.push(device(right, "R", "p"));
    let take = ThermaltakePanelModel::ToughLiquid6Inch;
    d.thermaltake.push(device(take, "K", "p"));
    d.jl.push(device(JlPanelModel::ChillArc360, "J", "p"));
    d.jonsbo.push(device(JonsboPanelModel::DS916, "N", "p"));
    d.vmax.push(device(VmaxPanelModel::Vmax46Inch, "V", "p"));
}

#[test]
fn every_family_can_have_a_hotkey() {
    let dir = TempDir::new();
    let mut ui = panels_page(&dir, one_of_each);
    // Eight cards and the bindings under them: the form must stay on the window.
    resize(&mut ui, 1300.0, 6000.0);
    click(&mut ui, "Global Hotkeys");
    let saved = [
        ("BeadaPanel Model Model5", "Beada|B|p"),
        ("Model REV_88INCH_USB", "Turing|T|"),
        ("Model HydroShiftIILcd", "LianLi|L|"),
        ("Model Unknown", "Thermalright|R|p"),
        ("Model ToughLiquid6Inch", "Thermaltake|K|p"),
        ("Model ChillArc360", "Jl|J|p"),
        ("Model DS916", "Jonsbo|N|p"),
        ("Model Vmax46Inch", "Vmax|V|p"),
    ];
    let chords = [
        Key::F1,
        Key::F2,
        Key::F3,
        Key::F4,
        Key::F5,
        Key::F6,
        Key::F7,
        Key::F8,
    ];
    for ((panel, _), pressed) in saved.iter().zip(chords) {
        capture(&mut ui, "Hotkey", ctrl_alt(), pressed);
        pick_in_form(&mut ui, "Panel", panel);
        pick_in_form(&mut ui, "Profile", "One");
        click(&mut ui, "Add");
    }
    let ends: Vec<_> = bindings(&ui)
        .iter()
        .map(|line| line.splitn(3, '|').last().unwrap().to_owned())
        .collect();
    assert_eq!(ends, saved.map(|(_, end)| end));
}
