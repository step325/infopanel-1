//! The USB panels of the program over made-up hardware: started and stopped as the
//! settings ask, fed with their profile, searched from the page. The nearest tests are
//! those of the drivers in `ip-panels`, which have no settings and no program.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::field_reassign_with_default
)]

mod common;
mod panel_bench;
mod windows_fake;

use std::time::Duration;

use common::Scratch;
use egui_kittest::kittest::Queryable;
use ip_model::{LcdRotation, Listed, ThermalrightDevice, ThermalrightPanelModel, TuringPanelModel};
use ip_transport::{DeviceInfo, FakeDevice, TransportKind, UsbId};
use ip_ui::{AppState, Page, PanelFamily, PanelKey, PanelStatus};
use panel_bench::{openings, program, turing_entry, with_turing};
use windows_fake::{Window, frame, play, until, wait};

fn status(state: &AppState) -> Option<&PanelStatus> {
    let key = PanelKey::new(PanelFamily::Turing, "panel-a", "COM3");
    state.panels.status.get(&key)
}

fn runs(window: &mut Window) {
    until(window, "not running", |state| {
        status(state).is_some_and(|status| status.running && status.frames_per_second > 0)
    });
}

fn change_panel(window: &mut Window, change: impl FnOnce(&mut ip_model::TuringDevice)) {
    let state = window.state_mut().state_mut();
    let Listed::Known(device) = &mut state.settings.devices.turing[0] else {
        panic!("the panel is gone");
    };
    change(device);
}

/// 05-02, 05-11, 05-12, 05-13, 05-14, 05-15, 03-65: the enabled panel is fed, a
/// change while it runs does not open it again, and switching it off closes it.
#[test]
fn a_saved_panel_follows_the_settings_while_the_program_runs() {
    let scratch = Scratch::new();
    let (bench, port) = with_turing("panel-a");
    let wiring = program(&scratch, &bench, |settings| {
        settings.multi_device.turing = true;
        settings
            .devices
            .turing
            .push(turing_entry("panel-a", "COM3"));
    });
    play(&wiring, |window, _| {
        runs(window);
        let written = port.sent().len();
        change_panel(window, |device| {
            device.base.brightness = 30;
            device.base.rotation = LcdRotation::Rotate180;
        });
        until(window, "nothing new is sent", |_| {
            port.sent().len() > written
        });
        assert_eq!(openings(&bench), 1, "not opened again");
        change_panel(window, |device| device.base.enabled = false);
        until(window, "still in the page", |state| status(state).is_none());
        let closed = port.sent().len();
        wait(window, Duration::from_millis(500));
        assert_eq!(port.sent().len(), closed, "nothing after the exit");
        change_panel(window, |device| device.base.enabled = true);
        runs(window);
        assert_eq!(openings(&bench), 2);
    });
}

/// 05-09, 05-10: one panel saved twice is opened once; suspend and resume, which the
/// events of Windows will call, stop and start all of them.
#[test]
fn one_panel_is_opened_once_and_all_can_be_suspended() {
    let scratch = Scratch::new();
    let (bench, _port) = with_turing("panel-a");
    let wiring = program(&scratch, &bench, |settings| {
        settings.multi_device.turing = true;
        let list = &mut settings.devices.turing;
        list.push(turing_entry("panel-a", "COM3"));
        list.push(turing_entry("PANEL-A", "COM3"));
    });
    play(&wiring, |window, _| {
        runs(window);
        wait(window, Duration::from_millis(1500));
        assert_eq!(openings(&bench), 1);
        window.state_mut().backend_mut().suspend_panels();
        until(window, "still running", |state| status(state).is_none());
        wait(window, Duration::from_millis(1500));
        assert_eq!(openings(&bench), 1, "nothing starts while suspended");
        window.state_mut().backend_mut().resume_panels();
        runs(window);
        assert_eq!(openings(&bench), 2);
    });
}

/// 05-04, 05-05, 05-19: the button of the page searches and the panel found is added
/// to the saved ones, with the model of its port.
#[test]
fn the_button_of_the_page_adds_the_panels_found() {
    let scratch = Scratch::new();
    let (bench, _port) = with_turing("panel-a");
    let wiring = program(&scratch, &bench, |settings| {
        settings.multi_device.turing = true;
    });
    play(&wiring, |window, _| {
        window.state_mut().state_mut().go_to(Page::UsbPanels);
        frame(window);
        window.get_by_label("Discover Devices").click();
        until(window, "no panel added", |state| {
            !state.settings.devices.turing.is_empty()
        });
        let state = window.state().state();
        let Listed::Known(device) = &state.settings.devices.turing[0] else {
            panic!("unreadable");
        };
        assert_eq!(device.model, TuringPanelModel::Turing35);
        assert_eq!(device.base.device_id, "panel-a");
        assert_eq!(device.base.device_location, "COM3");
    });
}

/// 06-25, 06-27, CFG-16: a panel saved as unknown says who it is; its model is
/// saved and it goes on running, not opened again. Its frames are prepared by
/// the drawing side.
#[test]
fn the_model_a_panel_answers_with_is_saved_without_opening_it_again() {
    let scratch = Scratch::new();
    let id = r"USB\VID_87AD&PID_70DB\1";
    let bench = common::Bench::default();
    let mut info = DeviceInfo::new(TransportKind::Bulk, id, "usb-1");
    info.usb_id = Some(UsbId::new(0x87ad, 0x70db));
    info.location = Some("Port_1".to_owned());
    bench.devices.set_devices(vec![info]);
    let panel = FakeDevice::new();
    let mut reply = [0; 64];
    reply[4..12].copy_from_slice(b"SSCRM-V1");
    (reply[24], reply[28]) = (4, 1);
    panel.push_read(&reply);
    bench.opener.set_device("usb-1", panel.clone());
    let wiring = program(&scratch, &bench, |settings| {
        settings.multi_device.thermalright = true;
        let mut device = ThermalrightDevice::default();
        device.model = ThermalrightPanelModel::from_xml("Unknown");
        device.base.device_id = id.to_owned();
        device.base.device_location = "Port_1".to_owned();
        device.base.enabled = true;
        device.base.profile_guid = common::DEMO.parse().unwrap();
        settings.devices.thermalright.push(Listed::Known(device));
    });
    let key = PanelKey::new(PanelFamily::Thermalright, id, "Port_1");
    play(&wiring, |window, _| {
        until(window, "not running", |state| {
            let status = state.panels.status.get(&key);
            status.is_some_and(|status| status.running && status.details.is_some())
        });
        let state = window.state().state();
        let Listed::Known(device) = &state.settings.devices.thermalright[0] else {
            panic!("unreadable");
        };
        assert_ne!(device.model.as_xml(), "Unknown");
        // The greeting and at least a picture.
        until(window, "no picture sent", |_| {
            panel.sent().iter().any(|sent| sent.len() > 1000)
        });
        wait(window, Duration::from_millis(1500));
        assert_eq!(openings(&bench), 1);
    });
    let saved = std::fs::read_to_string(scratch.path().join("data/settings.xml"));
    assert!(!saved.unwrap().contains("<Model>Unknown</Model>"));
}
