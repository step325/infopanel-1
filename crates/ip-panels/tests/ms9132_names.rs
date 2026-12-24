//! The name a bridge is saved by. The nearest, `ms9132_bridges.rs` and its
//! `a_bridge_saved_before_its_video_driver_is_the_same_after`, is at the limit
//! of lines and saves instance ids, not the name of the C#.
#![cfg(feature = "ms9132")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod ms9;

use ip_panels::PanelError;
use ip_panels::ms9132::{Ms9132Found, Ms9132Kind, discover};
use ip_transport::{DeviceInfo, TransportKind};
use ms9::{Bench, DS339_ID, at, case, edid, opened_paths, queue, saved_as, second_fake};

const SER2_ID: &str = r"USB\VID_345F&PID_9132\SER2";

fn hid(serial: &str, path: &str, place: &str) -> DeviceInfo {
    at(TransportKind::Hid, serial, path, Some(place))
}

fn video(serial: &str, path: &str, place: &str) -> DeviceInfo {
    at(TransportKind::Bulk, serial, path, Some(place))
}

fn listed_with(bench: &Bench, devices: Vec<DeviceInfo>) -> Vec<Ms9132Found> {
    bench.enumerator.set_devices(devices);
    discover(&mut bench.links(), bench.context()).unwrap()
}

// `JonsboPanelHelper.cs:74-79`: the name is that of the serial number of the
// HID interface, whatever the video driver.
#[test]
fn a_name_saved_before_the_video_driver_opens_its_bridge_after() {
    let bench = Bench::new(Ms9132Kind::Ds339);
    let other = second_fake(&bench);
    queue(&other, &edid("ds339"), &case("ds339.txt", "native"));
    bench.enumerator.set_devices(vec![
        hid("SER1", "hid-1", "p1"),
        hid("SER2", "hid-2", "p2"),
        video("", "usb-1", "p1"),
        video("", "usb-2", "p2"),
    ]);
    let _session = bench
        .open_with(saved_as(&bench, SER2_ID), 100)
        .ok()
        .unwrap();
    assert_eq!(opened_paths(&bench), ["usb-2", "hid-2"]);
}

#[test]
fn a_bridge_reserved_by_its_hid_name_is_not_taken_by_another_driver() {
    let bench = Bench::new(Ms9132Kind::Ds339);
    bench
        .enumerator
        .set_devices(vec![hid("SER1", "hid-1", "p1"), video("", "usb-1", "p1")]);
    let _held = saved_as(&bench, DS339_ID);
    let gone = saved_as(&bench, r"USB\VID_345F&PID_9132\GONE");
    let opened = bench.open_with(gone, 100);
    assert_eq!(opened.err(), Some(PanelError::NotFound));
    assert!(bench.panel.sent().is_empty());
}

#[test]
fn the_name_is_the_same_before_and_after_the_video_driver() {
    for serial_of_video in ["", "OTHER"] {
        let bench = Bench::new(Ms9132Kind::Ds339);
        let before = listed_with(&bench, vec![hid("SER1", "hid-1", "p1")]);
        let with_video = vec![
            hid("SER1", "hid-1", "p1"),
            video(serial_of_video, "usb-1", "p1"),
        ];
        let after = listed_with(&bench, with_video);
        let names = [&before[0].device_id, &after[0].device_id];
        assert_eq!(names, [DS339_ID, DS339_ID], "{serial_of_video:?}");
        if !serial_of_video.is_empty() {
            assert!(after[0].is(r"usb\vid_345f&pid_9132\other"));
        }
    }
}

#[test]
fn without_serial_numbers_the_old_name_is_still_recognized() {
    let bench = Bench::new(Ms9132Kind::Ds339);
    let before = listed_with(&bench, vec![hid("", "hid-1", "p1")]);
    let devices = vec![hid("", "hid-1", "p1"), video("", "usb-1", "p1")];
    let after = listed_with(&bench, devices);
    assert_ne!(after[0].device_id, before[0].device_id);
    assert!(after[0].is(&before[0].device_id));
    assert!(!after[0].is(DS339_ID));
}

#[test]
fn an_empty_place_is_as_a_missing_one() {
    for [of_hid, of_video] in [["p1", ""], ["", "p1"]] {
        let bench = Bench::new(Ms9132Kind::Ds339);
        bench
            .enumerator
            .set_devices(vec![hid("", "hid-1", of_hid), video("", "usb-1", of_video)]);
        queue(&bench.panel, &edid("ds339"), &case("ds339.txt", "native"));
        let found = bench.open_with(saved_as(&bench, DS339_ID), 100);
        assert_eq!(found.err(), None::<PanelError>, "{of_hid:?} {of_video:?}");
        assert_eq!(opened_paths(&bench), ["usb-1", "hid-1"]);
    }
}

/// Two bridges of one serial number, told apart by their places alone.
fn twins(bench: &Bench) {
    bench.enumerator.set_devices(vec![
        hid("SER1", "hid-1", "p1"),
        video("SER1", "usb-1", "p1"),
        hid("SER1", "hid-2", "p2"),
        video("SER1", "usb-2", "p2"),
    ]);
}

#[test]
fn a_name_of_two_bridges_alike_is_not_guessed() {
    let bench = Bench::new(Ms9132Kind::Ds339);
    let other = second_fake(&bench);
    twins(&bench);
    queue(&bench.panel, &edid("ds339"), &case("ds339.txt", "native"));
    queue(&other, &edid("ds339"), &case("ds339.txt", "native"));
    let opened = bench.open_with(saved_as(&bench, DS339_ID), 100);
    assert_eq!(opened.err(), Some(PanelError::Ambiguous));
    // Nothing but the probe reached either.
    assert_eq!((bench.panel.sent().len(), other.sent().len()), (5, 5));
}

#[test]
fn a_name_of_two_bridges_goes_to_the_one_whose_edid_is_of_the_driver() {
    let bench = Bench::new(Ms9132Kind::Ds339);
    let other = second_fake(&bench);
    twins(&bench);
    queue(&bench.panel, &edid("vmax"), &[]);
    queue(&other, &edid("ds339"), &case("ds339.txt", "native"));
    let _session = bench
        .open_with(saved_as(&bench, DS339_ID), 100)
        .ok()
        .unwrap();
    assert_eq!(bench.panel.sent().len(), 5);
}
