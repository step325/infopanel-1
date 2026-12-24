//! How the HID and video interfaces of two bridges are told apart, and a bridge
//! of which only the HID interface is listed. The nearest, `ms9132_devices.rs`,
//! gives every bridge both interfaces, a serial number of its own and no place.
#![cfg(feature = "ms9132")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod ms9;

use ip_panels::ms9132::{Ms9132Config, Ms9132Driver, Ms9132Kind, discover};
use ip_panels::{PanelDriver, PanelError, PanelSettings};
use ip_transport::{DeviceInfo, FakeDevice, TransportKind};
use ms9::{Bench, DS339_ID, case, edid, listed, queue, video_endpoint};

fn at(kind: TransportKind, serial: &str, path: &str, location: Option<&str>) -> DeviceInfo {
    let mut info = listed(kind, serial, path);
    info.instance_id = format!(r"{}\{path}", info.instance_id);
    info.location = location.map(str::to_owned);
    info
}

/// Two DS339: `hid-1`/`usb-1` on the fake of the bench, `hid-2`/`usb-2` on the
/// one returned.
fn two(bench: &Bench, serial: &str, places: [Option<&str>; 2]) -> FakeDevice {
    let other = FakeDevice::with_clock(bench.clock.clone());
    other.set_endpoints(vec![video_endpoint(0x04)]);
    bench.opener.set_device("hid-2", other.clone());
    bench.opener.set_device("usb-2", other.clone());
    let [first, second] = places;
    bench.enumerator.set_devices(vec![
        at(TransportKind::Hid, serial, "hid-1", first),
        at(TransportKind::Bulk, serial, "usb-1", first),
        at(TransportKind::Hid, serial, "hid-2", second),
        at(TransportKind::Bulk, serial, "usb-2", second),
    ]);
    other
}

fn driver_of(bench: &Bench, serial: &str, path: &str) -> Ms9132Driver {
    let config = Ms9132Config {
        kind: Ms9132Kind::Ds339,
        device_id: format!(r"USB\VID_345F&PID_9132\{serial}\{path}"),
    };
    Ms9132Driver::new(config, bench.links())
}

fn opened_paths(bench: &Bench) -> Vec<String> {
    let openings = bench.opener.openings().into_iter();
    openings.map(|opening| opening.path).collect()
}

#[test]
fn the_place_tells_two_bridges_of_one_serial_number_or_of_none() {
    for serial in ["SAME", ""] {
        let bench = Bench::new(Ms9132Kind::Ds339);
        let other = two(&bench, serial, [Some("port-1"), Some("port-2")]);
        queue(&other, &edid("ds339"), &case("ds339.txt", "native"));
        let driver = driver_of(&bench, serial, "usb-2");
        let _session = bench.open_with(driver, 100).ok().unwrap();
        assert_eq!(opened_paths(&bench), ["usb-2", "hid-2"], "{serial:?}");
        assert!(bench.panel.sent().is_empty());
    }
}

#[test]
fn two_bridges_that_cannot_be_told_apart_get_no_command() {
    for serial in ["SAME", ""] {
        let bench = Bench::new(Ms9132Kind::Ds339);
        let other = two(&bench, serial, [None, None]);
        let driver = driver_of(&bench, serial, "usb-2");
        let opened = bench.open_with(driver, 100);
        assert_eq!(opened.err(), Some(PanelError::NotFound), "{serial:?}");
        assert!(bench.panel.sent().is_empty() && other.sent().is_empty());
        let found = discover(&mut bench.links(), bench.context()).unwrap();
        assert_eq!(found.len(), 2, "{serial:?}");
    }
}

#[test]
fn hid_interfaces_of_two_devices_are_not_given_to_one_video_interface() {
    let bench = Bench::new(Ms9132Kind::Ds339);
    let other = FakeDevice::with_clock(bench.clock.clone());
    bench.opener.set_device("hid-2", other.clone());
    bench.enumerator.set_devices(vec![
        listed(TransportKind::Hid, "SER1", "hid-1"),
        listed(TransportKind::Hid, "SER2", "hid-2"),
        listed(TransportKind::Bulk, "", "usb-1"),
    ]);
    let driver = driver_of(&bench, "SER2", "");
    let opened = bench.open_with(driver, 100);
    assert_eq!(opened.err(), Some(PanelError::NotFound));
    assert!(bench.panel.sent().is_empty() && other.sent().is_empty());
}

#[test]
fn a_hid_at_another_place_is_of_another_device() {
    for serial in ["SAME", ""] {
        let bench = Bench::new(Ms9132Kind::Ds339);
        bench.enumerator.set_devices(vec![
            at(TransportKind::Bulk, serial, "usb-1", Some("port-1")),
            at(TransportKind::Hid, serial, "hid-1", Some("port-2")),
        ]);
        let driver = driver_of(&bench, serial, "usb-1");
        let opened = bench.open_with(driver, 100);
        assert_eq!(opened.err(), Some(PanelError::NotFound), "{serial:?}");
        assert!(bench.panel.sent().is_empty(), "{serial:?}");
    }
}

/// The `DeviceId` of the second of two bridges seen by their HID alone.
fn saved_without_driver(bench: &Bench, places: [Option<&str>; 2]) -> String {
    let [first, second] = places;
    bench.enumerator.set_devices(vec![
        at(TransportKind::Hid, "", "hid-1", first),
        at(TransportKind::Hid, "", "hid-2", second),
    ]);
    let found = discover(&mut bench.links(), bench.context()).unwrap();
    found[1].device_id.clone()
}

#[test]
fn a_bridge_saved_before_its_video_driver_is_the_same_after() {
    let places = [Some("port-1"), Some("port-2")];
    let bench = Bench::new(Ms9132Kind::Ds339);
    let saved = saved_without_driver(&bench, places);
    let other = two(&bench, "", places);
    queue(&other, &edid("ds339"), &case("ds339.txt", "native"));
    let config = Ms9132Config {
        kind: Ms9132Kind::Ds339,
        device_id: saved.clone(),
    };
    let held = Ms9132Driver::new(config, bench.links());
    // Another panel, whose own bridge is gone, does not take the saved one.
    queue(&bench.panel, &edid("ds339"), &case("ds339.txt", "native"));
    let gone = driver_of(&bench, "gone", "usb-9");
    drop(bench.open_with(gone, 100).ok().unwrap());
    assert!(opened_paths(&bench).ends_with(&["usb-1".into(), "hid-1".into()]));
    let _session = bench.open_with(held, 100).ok().unwrap();
    assert!(opened_paths(&bench).ends_with(&["usb-2".into(), "hid-2".into()]));
}

// `JonsboPanelHelper.cs:67-91` finds the DS339 by its HID interface alone, and
// `JonsboPanelDeviceTask.cs:308` says the video driver may be missing.
#[test]
fn a_bridge_without_its_video_interface_is_listed_and_says_what_is_missing() {
    let bench = Bench::new(Ms9132Kind::Ds339);
    let devices = vec![listed(TransportKind::Hid, "SER1", "hid-1")];
    bench.enumerator.set_devices(devices);
    queue(&bench.panel, &edid("ds339"), &[]);
    let found = discover(&mut bench.links(), bench.context()).unwrap();
    let seen: Vec<_> = found
        .iter()
        .map(|panel| (panel.device_id.as_str(), panel.kind))
        .collect();
    assert_eq!(seen, [(DS339_ID, Some(Ms9132Kind::Ds339))]);
    let probed = bench.panel.sent().len();
    let opened = bench
        .driver()
        .open(PanelSettings::default(), bench.context());
    assert_eq!(opened.err(), Some(PanelError::NoVideoInterface));
    assert_eq!(bench.panel.sent().len(), probed);
}

#[test]
fn the_hid_of_a_bridge_without_video_is_not_given_to_another() {
    let bench = Bench::new(Ms9132Kind::Ds339);
    let devices = vec![
        listed(TransportKind::Hid, "SER1", "hid-1"),
        listed(TransportKind::Hid, "SER2", "hid-2"),
        listed(TransportKind::Bulk, "SER2", "usb-2"),
    ];
    bench.enumerator.set_devices(devices);
    bench.opener.set_device("hid-2", bench.panel.clone());
    let found = discover(&mut bench.links(), bench.context()).unwrap();
    let ids: Vec<_> = found.iter().map(|panel| &panel.device_id[22..]).collect();
    assert_eq!(ids, ["SER2", "SER1"]);
    let opened = bench
        .driver()
        .open(PanelSettings::default(), bench.context());
    assert_eq!(opened.err(), Some(PanelError::NoVideoInterface));
}
