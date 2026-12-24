//! What goes wrong with the USB panels while the program runs: a write that fails and a
//! search of which only half can be made. The nearest tests are those of `panels.rs`,
//! which is at the limit of lines and has no failures.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;
mod panel_bench;
mod windows_fake;

use std::fs;
use std::time::Duration;

use common::{DEMO, Scratch, logged};
use egui_kittest::kittest::Queryable;
use ip_model::{Listed, TuringPanelModel};
use ip_transport::{FakeDevice, TransportError};
use ip_ui::{Page, PanelFamily, PanelKey};
use panel_bench::{openings, program, turing_entry, with_turing};
use windows_fake::{frame, play, until, wait};

/// A full picture of a Turing 3.5", two bytes for each pixel.
const PICTURE: usize = 320 * 480 * 2;

/// A profile with nothing that moves: its picture is made once.
fn still_profile(scratch: &Scratch) {
    let file = scratch.path().join(format!("data/profiles/{DEMO}.xml"));
    let none = "<?xml version=\"1.0\" encoding=\"utf-8\"?><ArrayOfDisplayItem />";
    fs::write(file, none).unwrap();
}

fn written(port: &FakeDevice) -> usize {
    port.sent().iter().map(Vec::len).sum()
}

/// A panel opened again after a failed write is given its picture, though the profile
/// has not changed (the new render task of the C# sends a full one).
#[test]
fn a_panel_opened_again_after_a_failed_write_gets_the_still_picture() {
    let scratch = Scratch::new();
    let (bench, port) = with_turing("panel-a");
    let wiring = program(&scratch, &bench, |settings| {
        settings.multi_device.turing = true;
        settings
            .devices
            .turing
            .push(turing_entry("panel-a", "COM3"));
    });
    still_profile(&scratch);
    play(&wiring, |window, _| {
        let key = PanelKey::new(PanelFamily::Turing, "panel-a", "COM3");
        until(window, "no first picture", |state| {
            state.panels.status.contains_key(&key) && written(&port) >= PICTURE
        });
        let before = written(&port);
        port.fail_write(0, TransportError::Timeout { transferred: 0 });
        // A new brightness is written, and that write fails.
        let state = window.state_mut().state_mut();
        let Listed::Known(device) = &mut state.settings.devices.turing[0] else {
            panic!("the panel is gone");
        };
        device.base.brightness = 30;
        until(window, "not opened again", |_| openings(&bench) == 2);
        until(window, "no picture after the failure", |_| {
            written(&port) >= before + PICTURE
        });
    });
}

/// `UpdateTuringPanelDeviceList`: the USB list that cannot be read does not hide the
/// panels of the serial ports, and the user is told.
#[test]
fn a_search_that_fails_by_half_adds_what_it_found_and_tells() {
    let scratch = Scratch::new();
    let (bench, _port) = with_turing("panel-a");
    let wiring = program(&scratch, &bench, |settings| {
        settings.multi_device.turing = true;
    });
    play(&wiring, |window, _| {
        window.state_mut().state_mut().go_to(Page::UsbPanels);
        frame(window);
        bench.devices.fail_next(TransportError::Unsupported);
        window.get_by_label("Discover Devices").click();
        until(window, "no panel added", |state| {
            !state.settings.devices.turing.is_empty()
        });
        window.run_steps(2);
        let told = window.query_all_by_label_contains("The search failed");
        assert!(told.count() > 0, "not told");
    });
}

/// 05-22: a saved model with no driver (the XuanFang 3.5") is warned of once, not tried
/// again however often the panels are looked at, and said on its page.
#[test]
fn a_model_with_no_driver_is_told_once_and_never_tried() {
    let scratch = Scratch::new();
    let (bench, _port) = with_turing("panel-a");
    let wiring = program(&scratch, &bench, |settings| {
        settings.multi_device.turing = true;
        let mut entry = turing_entry("panel-a", "COM3");
        if let Listed::Known(device) = &mut entry {
            device.model = TuringPanelModel::Xuanfang35;
        }
        settings.devices.turing.push(entry);
    });
    let logs = wiring.folders.logs.clone();
    play(&wiring, |window, _| {
        let key = PanelKey::new(PanelFamily::Turing, "panel-a", "COM3");
        until(window, "not told", |state| {
            state.panels.status.contains_key(&key)
        });
        window.state_mut().state_mut().go_to(Page::UsbPanels);
        window.run_steps(2);
        let shown = window.query_all_by_label_contains("Unsupported model");
        assert!(shown.count() > 0, "not on the page");
        // Each change of its settings has the panels looked at again.
        for brightness in [30, 40, 50] {
            let state = window.state_mut().state_mut();
            let Listed::Known(device) = &mut state.settings.devices.turing[0] else {
                panic!("the panel is gone");
            };
            device.base.brightness = brightness;
            wait(window, Duration::from_millis(200));
        }
    });
    let log = logged(&logs);
    assert_eq!(log.matches("Unsupported model").count(), 1, "{log}");
    assert_eq!(openings(&bench), 0);
}
