//! The advanced controls of a panel, family by family (`UsbPanelsPage.xaml`). Nearest:
//! `profile_rotation_enable_and_removal_write_the_device` (`panels.rs`), about what all
//! panels share.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use egui_kittest::kittest::Queryable;
use ip_model::{JonsboPanelModel, ThermalrightPanelModel, TuringPanelModel};

#[test]
fn a_jonsbo_and_a_vmax_show_what_their_family_saves() {
    let dir = TempDir::new();
    let mut ui = panels_page(&dir, |state| {
        let vmax = device(ip_model::VmaxPanelModel::Vmax46Inch, "V", "a");
        state.settings.devices.vmax.push(vmax);
        state.settings.multi_device.vmax = true;
    });
    advanced(&mut ui);
    for label in ["Brightness", "Target FPS", "JPEG Quality"] {
        assert!(has_slider(&ui, label), "{label}");
    }
    click(&mut ui, "ScreenSwitch");
    slide(&mut ui, "Brightness", 2000.0);
    slide(&mut ui, "Target FPS", 2000.0);
    let vmax = devices(&ui).vmax[0].known().unwrap();
    assert!(!vmax.options.screen_switch);
    assert_eq!(vmax.base.brightness, 99, "the setter keeps it below 100");
    assert_eq!(vmax.options.stream.target_frame_rate, 30);
}

#[test]
fn the_advanced_controls_depend_on_the_model() {
    let dir = TempDir::new();
    let mut ui = panels_page(&dir, |state| {
        let serial = device(TuringPanelModel::Turing35, "S", "a");
        state.settings.devices.turing.push(serial);
        state.settings.multi_device.turing = true;
    });
    advanced(&mut ui);
    assert!(has_slider(&ui, "Brightness"));
    assert!(
        !has_slider(&ui, "Target FPS"),
        "a serial Turing has no stream"
    );
    assert!(!has_slider(&ui, "JPEG Quality"));
    assert!(!shows(&ui, "Flicker Fix"));
}

#[test]
fn a_thermalright_offers_mask_and_flicker_fix_to_its_models() {
    let dir = TempDir::new();
    let page = |model| {
        let mut ui = panels_page(&dir, |state| {
            let panel = device(model, "R", "a");
            state.settings.devices.thermalright.push(panel);
            state.settings.multi_device.thermalright = true;
        });
        advanced(&mut ui);
        ui
    };
    let mut ui = page(ThermalrightPanelModel::WonderVision360);
    assert!(!shows(&ui, "Flicker Fix"));
    choose(&mut ui, "Mask", "Rounded Left");
    let panel = devices(&ui).thermalright[0].known().unwrap().clone();
    assert_eq!(
        panel.options.display_mask,
        ip_model::DisplayMask::RoundedLeft
    );
    let mut ui = page(ThermalrightPanelModel::TrofeoVision916V2);
    assert!(!shows(&ui, "Mask"));
    click(&mut ui, "Flicker Fix");
    assert!(
        devices(&ui).thermalright[0]
            .known()
            .unwrap()
            .options
            .flicker_fix
    );
    // The only model the fake draws without JPEG.
    let ui = page(ThermalrightPanelModel::AliVision320x240);
    assert!(has_slider(&ui, "Target FPS"));
    assert!(!has_slider(&ui, "JPEG Quality"));
}

#[test]
fn the_sliders_keep_the_limits_of_their_family() {
    let dir = TempDir::new();
    let mut ui = panels_page(&dir, |state| {
        let jonsbo = device(JonsboPanelModel::DS916, "J", "a");
        state.settings.devices.jonsbo.push(jonsbo);
        state.settings.multi_device.jonsbo = true;
    });
    advanced(&mut ui);
    let quality = |ui: &Ui| {
        let panel = devices(ui).jonsbo[0].known().unwrap();
        (panel.options.target_frame_rate, panel.options.jpeg_quality)
    };
    assert_eq!(quality(&ui), (15, 80), "shown, not changed");
    slide(&mut ui, "Target FPS", 2000.0);
    slide(&mut ui, "JPEG Quality", -2000.0);
    assert_eq!(quality(&ui), (60, 50));
    slide(&mut ui, "JPEG Quality", 7.0);
    assert_eq!(quality(&ui).1 % 5, 0, "TickFrequency 5");
    slide(&mut ui, "Brightness", -2000.0);
    assert_eq!(devices(&ui).jonsbo[0].known().unwrap().base.brightness, 0);
}

#[test]
fn two_panels_of_a_model_have_widgets_of_their_own() {
    let dir = TempDir::new();
    let mut ui = panels_page(&dir, |state| {
        for place in ["a", "b"] {
            let panel = device(JonsboPanelModel::DS339, "J", place);
            state.settings.devices.jonsbo.push(panel);
        }
        state.settings.multi_device.jonsbo = true;
    });
    ui.get_all_by_label("Advanced").next().unwrap().click();
    ui.run();
    assert_eq!(
        ui.query_all_by_label("Brightness").count(),
        1,
        "one card opened"
    );
}
