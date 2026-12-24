//! The searches made of two lists, one of which cannot be read.

use ip_transport::TransportKind;
use ip_ui::PanelFamily;

use super::devices::{Bench, bridge, bulk, port, search_of};

/// One panel behind each of the lists of the Turing and Jonsbo searches.
fn bench(unreadable: &[TransportKind]) -> Bench {
    let bench = Bench {
        unreadable: unreadable.to_vec(),
        ..Bench::default()
    };
    let [hid, video] = bridge();
    bench.devices.set_devices(vec![
        bulk((0x1cbe, 0x0088), "turing-usb", "Port_1"),
        port((0x1d6b, 0x0106), "turing-serial", "COM4"),
        port((0x33c3, 0xf101), "ds916", "COM5"),
        hid,
        video,
    ]);
    bench
}

/// `UpdateTuringPanelDeviceList` and `JonsboPanelHelper.ScanDevices`: each of the two
/// halves has its own `try`, so the one that fails does not hide the other.
#[test]
fn a_list_that_cannot_be_read_does_not_hide_the_panels_of_the_other() {
    let cases = [
        (PanelFamily::Turing, TransportKind::Bulk, "turing-serial"),
        (PanelFamily::Turing, TransportKind::Serial, "turing-usb"),
        (PanelFamily::Jonsbo, TransportKind::Serial, "SER1"),
        (PanelFamily::Jonsbo, TransportKind::Bulk, "ds916"),
    ];
    for (family, unreadable, left) in cases {
        let found = search_of(bench(&[unreadable])).run(family).unwrap();
        let ids: Vec<&str> = found.panels.iter().map(|p| p.device_id.as_str()).collect();
        let [id] = ids.as_slice() else {
            panic!("{family:?} without {unreadable:?}: {ids:?}");
        };
        assert!(id.ends_with(left), "{id}");
        let why = "operation not supported";
        let [failure] = found.failures.as_slice() else {
            panic!("{:?}", found.failures);
        };
        assert!(failure.contains(why), "{failure}");
    }
}

#[test]
fn a_search_whose_two_lists_fail_is_a_failed_search() {
    for family in [PanelFamily::Turing, PanelFamily::Jonsbo] {
        let blind = bench(&[TransportKind::Bulk, TransportKind::Serial]);
        let why = search_of(blind).run(family).unwrap_err();
        assert!(why.contains("operation not supported"), "{why}");
    }
}
