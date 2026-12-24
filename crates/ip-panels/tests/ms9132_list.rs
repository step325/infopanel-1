//! The list for the user and what it leaves alone. The nearest,
//! `ms9132_names.rs`, is at the limit of lines.
#![cfg(feature = "ms9132")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod ms9;

use ip_panels::ms9132::{Ms9132Found, Ms9132Kind, discover};
use ip_transport::DeviceInfo;
use ms9::table::{BARE, hid, name, video};
use ms9::{Bench, case, queue, saved_as};

fn list(bench: &Bench, devices: Vec<DeviceInfo>) -> Vec<Ms9132Found> {
    bench.enumerator.set_devices(devices);
    discover(&mut bench.links(), bench.context()).unwrap()
}

#[test]
fn a_bridge_without_serial_number_is_the_one_the_c_sharp_saved() {
    let bench = Bench::new(Ms9132Kind::Ds339);
    let found = list(&bench, vec![hid(1, "", "p1"), video(1, "", "p1")]);
    assert!(found[0].is(BARE));
    let found = list(&bench, vec![hid(1, "SER1", "p1"), video(1, "", "p1")]);
    assert!(!found[0].is(BARE));
    // The C# looks at the serial number of the HID interface alone.
    let found = list(&bench, vec![hid(1, "", "p1"), video(1, "V1", "p1")]);
    assert!(found[0].is(BARE));
}

#[test]
fn a_name_of_two_bridges_is_listed_by_their_interfaces() {
    for serial in ["SAME", ""] {
        let bench = Bench::new(Ms9132Kind::Ds339);
        let devices = vec![
            hid(1, serial, "p1"),
            video(1, serial, "p1"),
            hid(2, serial, "p2"),
            video(2, serial, "p2"),
        ];
        let found = list(&bench, devices);
        let ids: Vec<_> = found.iter().map(|panel| panel.device_id.as_str()).collect();
        let wanted = [1, 2].map(|n| format!(r"{BARE}{serial}\usb-{n}"));
        assert_eq!(ids, wanted, "{serial:?}");
    }
}

#[test]
fn the_hid_of_a_running_panel_is_not_queried_while_its_video_is_gone() {
    let bench = Bench::new(Ms9132Kind::Ds339);
    bench
        .enumerator
        .set_devices(vec![hid(1, "SER1", "p1"), video(1, "SER1", "p1")]);
    queue(&bench.panel, &bench.edid, &case("ds339.txt", "native"));
    let driver = saved_as(&bench, &name("SER1"));
    let _session = bench.open_with(driver, 100).ok().unwrap();
    let before = bench.panel.sent().len();
    let found = list(&bench, vec![hid(1, "SER1", "p1")]);
    assert_eq!((found.len(), bench.panel.sent().len() - before), (0, 0));
}
