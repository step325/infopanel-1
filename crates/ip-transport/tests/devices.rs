//! Device identity and enumeration.

use std::time::Duration;

use ip_transport::{
    Clock, DeviceEnumerator, DeviceInfo, FakeClock, FakeEnumerator, Timeout, TransportError,
    TransportKind, UsbId,
};

const SCAN: Timeout = Timeout::from_millis(5000);

fn panel(kind: TransportKind, path: &str) -> DeviceInfo {
    let mut info = DeviceInfo::new(kind, "USB\\VID_4E58&PID_1001\\ABC", path);
    info.usb_id = Some(UsbId::new(0x4e58, 0x1001));
    info
}

#[test]
fn a_new_entry_holds_only_what_every_device_has() {
    let info = DeviceInfo::new(
        TransportKind::Scsi,
        "SCSI\\USBLCD_Panel",
        "\\\\.\\PhysicalDrive1",
    );
    assert_eq!(info.instance_id, "SCSI\\USBLCD_Panel");
    assert_eq!(info.path, "\\\\.\\PhysicalDrive1");
    assert_eq!(
        (info.usb_id, info.serial_number, info.location),
        (None, None, None)
    );
    assert_eq!((info.driver, info.report_lengths), (None, None));
    assert_eq!(info.parent_id, None);
}

#[test]
fn the_list_holds_the_devices_of_the_asked_kind() {
    let serial = panel(TransportKind::Serial, "COM3");
    let bulk = panel(TransportKind::Bulk, "usb-1");
    let enumerator = FakeEnumerator::new();
    enumerator.set_devices(vec![serial.clone(), bulk]);
    let mut boxed: Box<dyn DeviceEnumerator> = Box::new(enumerator.clone());
    assert_eq!(boxed.devices(TransportKind::Serial, SCAN), Ok(vec![serial]));
    assert_eq!(boxed.devices(TransportKind::Hid, SCAN), Ok(vec![]));
    assert_eq!(enumerator.listings(), 2);
}

#[test]
fn an_unplugged_device_leaves_the_list_and_a_scan_can_fail() {
    let clock = FakeClock::new();
    let mut enumerator = FakeEnumerator::with_clock(clock.clone());
    enumerator.set_devices(vec![panel(TransportKind::Hid, "hid-1")]);
    enumerator.fail_next(TransportError::Timeout { transferred: 0 });
    let failed = enumerator.devices(TransportKind::Hid, SCAN);
    assert_eq!(failed, Err(TransportError::Timeout { transferred: 0 }));
    assert_eq!(clock.now(), Duration::from_secs(5));
    assert_eq!(
        enumerator
            .devices(TransportKind::Hid, SCAN)
            .map(|d| d.len()),
        Ok(1)
    );
    enumerator.set_devices(vec![]);
    assert_eq!(enumerator.devices(TransportKind::Hid, SCAN), Ok(vec![]));
}

/// What a search tells a wrong driver by (UI-76): present, but in no bulk list.
#[test]
fn the_devices_without_a_usable_driver_are_listed_apart() {
    let mut orphan = panel(TransportKind::Bulk, "usb-2");
    orphan.driver = Some("libusbK".to_owned());
    let enumerator = FakeEnumerator::new();
    enumerator.set_without_usb_driver(vec![orphan.clone()]);
    let mut boxed: Box<dyn DeviceEnumerator> = Box::new(enumerator.clone());
    assert_eq!(boxed.without_usb_driver(SCAN), Ok(vec![orphan]));
    assert_eq!(boxed.devices(TransportKind::Bulk, SCAN), Ok(vec![]));
    assert_eq!(enumerator.listings(), 1, "only the bulk list is counted");
}
