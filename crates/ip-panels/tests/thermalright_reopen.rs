//! The same driver opened again: the model recognized at one opening is the one
//! of the next, as the C# does by writing `_device.Model` (`TDT:781`, `:1097`)
//! and reading `ModelInfo` in the next task (`TDT:70-75`). The nearest,
//! `thermalright_chizhu.rs` and `thermalright_ly_rules.rs`, open a driver once.
#![cfg(feature = "thermalright")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod tr;

use ip_panels::thermalright::Identity;
use ip_panels::{PanelDriver, PanelSettings};
use tr::{Bench, chizhu_reply, model};

/// Opens twice with one driver, the panel silent the second time; returns the
/// model and size of both sessions.
fn twice(bench: &Bench, first: &[u8]) -> [(&'static str, u32, u32); 2] {
    let mut driver = bench.driver();
    bench.panel.push_read(first);
    let mut seen = || {
        let settings = PanelSettings::default();
        let session = driver.open(settings, bench.context()).ok().unwrap();
        let described = session.description();
        (described.model, described.width, described.height)
    };
    [seen(), seen()]
}

#[test]
fn a_chizhu_keeps_the_recognized_model_when_it_stops_answering() {
    for saved in [None, Some(model("WonderVision360"))] {
        let bench = Bench::chizhu(saved);
        let seen = twice(&bench, &chizhu_reply("SSCRM-V1", 4, 1));
        assert_eq!(seen, [("Hyper Vision", 480, 480); 2], "{saved:?}");
    }
}

#[test]
fn an_ly_keeps_the_recognized_model_when_it_stops_answering() {
    let bench = Bench::bulk("TrofeoVision916");
    let mut reply = [0; 32];
    reply[20] = 5;
    let seen = twice(&bench, &reply);
    assert_eq!(seen, [("Trofeo Vision 11.3\"", 1920, 400); 2]);
}

// `TDT:826`, `:840-841` write the serial number and the device information in
// the runtime properties only when an answer has them; they outlive the task.
#[test]
fn what_a_panel_said_of_itself_stays_when_it_stops_answering() {
    let bench = Bench::chizhu(None);
    let mut reply = chizhu_reply("SSCRM-V1", 4, 1);
    reply[17] = 0x10;
    bench.panel.push_read(&reply);
    let mut driver = bench.driver();
    let slot = driver.identity();
    let mut told = || -> Identity {
        let settings = PanelSettings::default();
        drop(driver.open(settings, bench.context()).ok().unwrap());
        slot.get().unwrap()
    };
    let first = told();
    assert!(first.serial_number.is_some() && first.details.is_some());
    assert_eq!(told(), first);
}
