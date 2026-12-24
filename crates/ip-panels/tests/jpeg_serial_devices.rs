//! Which port is taken, the compatible PIDs and the policy of the panel.

#![cfg(feature = "jpeg-serial")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod js;

use std::time::Duration;

use ip_panels::jpeg_serial::{JL_OEM_PIDS, JpegSerialModel, discover};
use ip_panels::{PanelDriver, PanelError};
use js::{Bench, SAVED_ID, listed};

#[test]
fn the_saved_identifier_wins_over_the_saved_port() {
    let bench = Bench::new(JpegSerialModel::ChillArc360);
    bench.opener.set_device("COM9", bench.port.clone());
    bench.enumerator.set_devices(vec![
        listed("COM5", r"USB\VID_33C3&PID_7788\OTHER", 0x7788),
        listed("COM9", SAVED_ID, 0x7788),
    ]);
    let _session = bench.open();
    assert_eq!(bench.opener.openings()[0].path, "COM9");
}

#[test]
fn the_saved_port_is_taken_when_no_identifier_matches() {
    let bench = Bench::new(JpegSerialModel::ChillArc360);
    bench.enumerator.set_devices(vec![
        listed("COM4", "a", 0x7788),
        listed("COM5", "b", 0x7788),
    ]);
    let _session = bench.open();
    assert_eq!(bench.opener.openings()[0].path, "COM5");
}

#[test]
fn a_port_of_another_device_is_not_opened() {
    // The C# opens the saved COM whatever is behind it.
    let bench = Bench::new(JpegSerialModel::Ds916);
    bench
        .enumerator
        .set_devices(vec![listed("COM5", "a", 0x7788)]);
    assert_eq!(bench.open_at(100).err(), Some(PanelError::NotFound));
}

#[test]
fn the_pids_of_other_brands_are_an_option() {
    assert_eq!(JL_OEM_PIDS, 0x7791..=0x7810);
    let bench = Bench::new(JpegSerialModel::ChillArc360);
    let other = listed("COM5", SAVED_ID, 0x7795);
    assert!(!bench.driver().recognizes(&other));
    let mut config = bench.config();
    config.oem_pids = true;
    let driver = bench.driver_with(config);
    assert!(driver.recognizes(&other));
    // The SPI variant speaks another protocol.
    assert!(!driver.recognizes(&listed("COM5", SAVED_ID, 0x7793)));
    assert!(!driver.recognizes(&listed("COM5", SAVED_ID, 0xf101)));
}

#[test]
fn the_list_names_each_port_with_its_model() {
    let bench = Bench::new(JpegSerialModel::Ds916);
    bench.enumerator.set_devices(vec![
        listed("COM1", "a", 0xf101),
        listed("COM2", "b", 0x7788),
        listed("COM3", "c", 0x7800),
        listed("COM4", "d", 0x1234),
    ]);
    let mut links = bench.links();
    let found = |links: &mut _, oem| {
        let panels = discover(links, oem).unwrap().into_iter();
        let seen: Vec<_> = panels.map(|(info, model)| (info.path, model)).collect();
        seen
    };
    let plain = [
        ("COM1".to_owned(), JpegSerialModel::Ds916),
        ("COM2".to_owned(), JpegSerialModel::ChillArc360),
    ];
    assert_eq!(found(&mut links, false), plain);
    assert_eq!(found(&mut links, true).len(), 3);
}

#[test]
fn a_panel_is_opened_again_after_the_start_delay() {
    let policy = Bench::new(JpegSerialModel::Ds916)
        .driver()
        .lifecycle_policy();
    assert_eq!(policy.start_delay, Duration::from_millis(300));
    assert_eq!(
        policy.retry_delays.last(),
        Some(&Duration::from_millis(5000))
    );
}
