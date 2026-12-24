//! Which bridge is taken, its two interfaces, and what is said while running.

#![cfg(feature = "ms9132")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod ms9;

use std::time::Duration;

use ip_panels::ms9132::{Ms9132Kind, discover};
use ip_panels::{PanelDriver, PanelError};
use ip_transport::{FakeDevice, TransportError, TransportKind};
use ms9::{Bench, case, edid, fitting, listed, queue, video_endpoint};

/// Adds a second bridge, `SER2`, with its own journal and endpoints.
fn second(bench: &Bench, first_serial: &str) -> FakeDevice {
    let other = FakeDevice::with_clock(bench.clock.clone());
    other.set_endpoints(vec![video_endpoint(0x04)]);
    bench.opener.set_device("hid-2", other.clone());
    bench.opener.set_device("usb-2", other.clone());
    bench.enumerator.set_devices(vec![
        listed(TransportKind::Hid, first_serial, "hid-1"),
        listed(TransportKind::Bulk, first_serial, "usb-1"),
        listed(TransportKind::Hid, "SER2", "hid-2"),
        listed(TransportKind::Bulk, "SER2", "usb-2"),
    ]);
    other
}

fn opened_paths(bench: &Bench) -> Vec<String> {
    let openings = bench.opener.openings().into_iter();
    openings.map(|opening| opening.path).collect()
}

#[test]
fn each_driver_takes_the_bridge_whose_edid_is_its_own() {
    // SER1, which both have saved, is a DS339; SER2 a VMAX.
    let mut bench = Bench::new(Ms9132Kind::Vmax46);
    let other = second(&bench, "SER1");
    queue(&bench.panel, &edid("ds339"), &[]);
    queue(&other, &edid("vmax"), &case("vmax.txt", "default"));
    let _session = bench.open_with(bench.driver(), 100).ok().unwrap();
    assert_eq!(opened_paths(&bench).last().unwrap(), "hid-2");
    // Nothing but the probe reached the DS339.
    assert_eq!(bench.panel.sent().len(), 5);

    bench = Bench::new(Ms9132Kind::Ds339);
    let other = second(&bench, "SER1");
    queue(&bench.panel, &edid("ds339"), &case("ds339.txt", "native"));
    queue(&other, &edid("vmax"), &[]);
    let _session = bench.open_with(bench.driver(), 100).ok().unwrap();
    assert!(!opened_paths(&bench).contains(&"usb-2".to_owned()));
}

#[test]
fn a_bridge_held_by_one_driver_is_not_taken_by_another() {
    let bench = Bench::new(Ms9132Kind::Ds339);
    let _session = bench.open(100);
    let again = bench.open_with(bench.driver(), 100);
    assert_eq!(again.err(), Some(PanelError::NotFound));
}

#[test]
fn two_bridges_of_neither_saved_name_are_not_guessed() {
    let bench = Bench::new(Ms9132Kind::Vmax46);
    let other = second(&bench, "SER9");
    queue(&bench.panel, &edid("vmax"), &[]);
    queue(&other, &edid("vmax"), &[]);
    let opened = bench.open_with(bench.driver(), 100);
    assert_eq!(opened.err(), Some(PanelError::NotFound));
}

#[test]
fn a_hid_collection_that_refuses_is_passed_over() {
    let bench = Bench::new(Ms9132Kind::Ds339);
    let dead = FakeDevice::with_clock(bench.clock.clone());
    dead.fail_write(0, TransportError::Unsupported);
    bench.opener.set_device("hid-0", dead);
    bench.enumerator.set_devices(vec![
        listed(TransportKind::Hid, "SER1", "hid-0"),
        listed(TransportKind::Hid, "SER1", "hid-1"),
        listed(TransportKind::Bulk, "SER1", "usb-1"),
    ]);
    let _session = bench.open(100);
    assert_eq!(opened_paths(&bench), ["usb-1", "hid-0", "hid-1"]);
}

#[test]
fn without_the_video_interface_nothing_is_powered_on() {
    let bench = Bench::new(Ms9132Kind::Ds339);
    bench.opener.fail_next(TransportError::AccessDenied);
    let opened = bench.open_with(bench.driver(), 100);
    let denied = PanelError::Transport(TransportError::AccessDenied);
    assert_eq!(opened.err(), Some(denied));
    assert!(bench.panel.sent().is_empty());
}

#[test]
fn the_screen_switch_is_applied_after_the_next_picture_and_retried() {
    let bench = Bench::new(Ms9132Kind::Vmax46);
    queue(&bench.panel, &bench.edid, &case("vmax.txt", "default"));
    let mut driver = bench.driver();
    let switch = driver.screen_switch();
    let mut session = driver
        .open(Default::default(), bench.context())
        .ok()
        .unwrap();
    let frame = fitting(session.as_ref());
    session.send(&frame, bench.context()).unwrap();

    switch.set(false);
    let before = bench.panel.sent().len();
    // No reply is left: the first report of the switch fails, and the pictures
    // go on.
    session.send(&frame, bench.context()).unwrap();
    session.send(&frame, bench.context()).unwrap();
    let after = bench.panel.sent().split_off(before);
    let tries = after.iter().filter(|data| data[..3] == [0xb5, 0xf0, 0x05]);
    assert_eq!(tries.count(), 2);
}

#[test]
fn the_vmax_status_is_read_every_half_second_only() {
    let bench = Bench::new(Ms9132Kind::Vmax46);
    let mut session = bench.open(100);
    let frame = fitting(session.as_ref());
    let mut polls = Vec::new();
    for wait in [0, 100, 400] {
        bench.clock.advance(Duration::from_millis(wait));
        let before = bench.panel.sent().len();
        session.send(&frame, bench.context()).unwrap();
        let sent = bench.panel.sent().split_off(before);
        let poll = |data: &&Vec<u8>| data[..3] == [0xb5, 0x00, 0x32];
        polls.push(sent.iter().filter(poll).count());
    }
    assert_eq!(polls, [1, 0, 1]);
}

#[test]
fn the_list_tells_the_two_panels_apart() {
    let bench = Bench::new(Ms9132Kind::Vmax46);
    let other = second(&bench, "SER1");
    queue(&bench.panel, &edid("ds339"), &[]);
    queue(&other, &edid("zeros"), &[]);
    let found = discover(&mut bench.links(), bench.context()).unwrap();
    let seen: Vec<_> = found
        .iter()
        .map(|panel| (panel.device_id.as_str(), panel.kind))
        .collect();
    let first = r"USB\VID_345F&PID_9132\SER1";
    let unread = r"USB\VID_345F&PID_9132\SER2";
    // An EDID that cannot be read names no panel.
    assert_eq!(seen, [(first, Some(Ms9132Kind::Ds339)), (unread, None)]);
}

#[test]
fn what_the_panel_says_of_itself_is_left_for_the_application() {
    let bench = Bench::new(Ms9132Kind::Ds339);
    queue(&bench.panel, &bench.edid, &case("ds339.txt", "native"));
    let driver = bench.driver();
    let slot = driver.identity();
    let _session = bench.open_with(driver, 100).ok().unwrap();
    let identity = slot.get().unwrap();
    assert_eq!(identity.name.as_deref(), Some("VMAXB01"));
    assert_eq!((identity.width, identity.height), (376, 960));
    assert_eq!(identity.connected, Some(true));
}

#[test]
fn only_the_two_interfaces_of_the_bridge_are_recognized() {
    let driver = Bench::new(Ms9132Kind::Ds339).driver();
    assert!(driver.recognizes(&listed(TransportKind::Bulk, "A", "usb")));
    assert!(driver.recognizes(&listed(TransportKind::Hid, "A", "hid")));
    assert!(!driver.recognizes(&listed(TransportKind::Serial, "A", "COM1")));
}
