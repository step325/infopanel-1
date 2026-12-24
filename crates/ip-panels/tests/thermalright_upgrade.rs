//! Which bulk interface a Trofeo moves to when two panels are connected. The C#
//! takes the first of the vendor and product (`TDT:1742-1811`): that is
//! corrected. The nearest, `thermalright_devices.rs`, chooses the HID one.
#![cfg(feature = "thermalright")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod tr;

use ip_panels::{PanelDriver, PanelSettings};
use ip_transport::DeviceInfo;
use tr::{Bench, TROFEO_BULK, bulk_at, bulk_info, connect, hid_info, open, opened_paths, saved_at};
use tr::{fitting, journal, trofeo_reply};

fn hid_located(path: &str, location: &str) -> DeviceInfo {
    let mut info = hid_info(path);
    info.location = Some(location.to_owned());
    info
}

#[test]
fn each_of_two_trofeo_takes_the_bulk_interface_of_its_own_device() {
    let bench = Bench::trofeo("TrofeoVision");
    let devices = vec![
        hid_located("hid-1", "port-1"),
        hid_located("hid-2", "port-2"),
        bulk_at("usb-9", "port-2"),
        bulk_at("usb-8", "port-1"),
    ];
    connect(&bench, devices);
    let _a = open(&bench, &mut saved_at(&bench, "hid-1")).ok().unwrap();
    let _b = open(&bench, &mut saved_at(&bench, "hid-2")).ok().unwrap();
    assert_eq!(opened_paths(&bench), ["hid-1", "usb-8", "hid-2", "usb-9"]);
}

#[test]
fn bulk_interfaces_that_cannot_be_told_apart_are_left_alone() {
    let bench = Bench::trofeo("TrofeoVision");
    let devices = vec![
        hid_info("hid-1"),
        hid_info("hid-2"),
        bulk_info("usb-8", "usb-8", TROFEO_BULK),
        bulk_info("usb-9", "usb-9", TROFEO_BULK),
    ];
    connect(&bench, devices);
    let _a = open(&bench, &mut saved_at(&bench, "hid-1")).ok().unwrap();
    assert_eq!(opened_paths(&bench), ["hid-1"]);
    // One bulk interface may be that of the other panel.
    connect(
        &bench,
        vec![
            hid_info("hid-1"),
            hid_info("hid-2"),
            bulk_info("usb-8", "usb-8", TROFEO_BULK),
        ],
    );
    let _b = open(&bench, &mut saved_at(&bench, "hid-2")).ok().unwrap();
    assert_eq!(opened_paths(&bench), ["hid-1", "hid-2"]);
}

// The Linux port never switches (`ThermalrightPanelDeviceTask.cs:1888-1894`
// there) and reports the 6.86" verified on hardware.
#[test]
fn the_linux_variant_keeps_the_pictures_on_hid() {
    let bench = Bench::trofeo("TrofeoVision").with_bulk(&[vec![0x02]]);
    bench.encoder.sized(10);
    bench.panel.push_read(&trofeo_reply(0x80));
    let mut driver = bench.driver().keeping_hid();
    let settings = PanelSettings::default();
    let mut session = driver.open(settings, bench.context()).ok().unwrap();
    let picture = fitting(session.as_ref(), [0; 3]);
    session.send(&picture, bench.context()).unwrap();
    assert_eq!(opened_paths(&bench), ["hid-1"]);
    assert!(journal(&bench.panel).last().unwrap().starts_with("H 5000"));
}
