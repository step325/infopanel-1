//! Opening devices and closing them. No oracle: no packet is built here. The C#
//! opens inside the drivers (`JonsboMs9132Device.cs:150-195`).

use std::time::Duration;

use ip_transport::{
    DeviceInfo, DeviceOpener, FakeClock, FakeDevice, FakeOpener, Opening, Operation, OutEndpoint,
    ReportId, SerialSettings, Timeout, TransportError, TransportKind,
};

const SHORT: Timeout = Timeout::from_millis(100);

fn info(kind: TransportKind, path: &str) -> DeviceInfo {
    DeviceInfo::new(kind, path, path)
}

// The exit sequence must reach the device before it is closed.
#[test]
fn a_transport_records_its_closing_after_the_last_write() {
    let panel = FakeDevice::new();
    let opener = FakeOpener::new();
    opener.set_device("usb-1", panel.clone());
    let mut boxed: Box<dyn DeviceOpener> = Box::new(opener.clone());
    let out = OutEndpoint::new(0x04);
    let bulk_info = info(TransportKind::Bulk, "usb-1");
    let mut bulk = boxed.open_bulk(&bulk_info, 3, SHORT).ok().unwrap();
    bulk.write(out, &[0x55], SHORT).unwrap();
    drop(bulk);
    let written = Operation::BulkWrite {
        endpoint: out,
        data: vec![0x55],
    };
    assert_eq!(
        panel.operations(),
        vec![
            Operation::Opened(TransportKind::Bulk),
            written,
            Operation::Closed(TransportKind::Bulk),
        ]
    );
    assert_eq!(panel.records()[2].timeout, None);
    let asked = Opening {
        at: Duration::ZERO,
        kind: TransportKind::Bulk,
        path: "usb-1".into(),
        interface: Some(3),
        settings: None,
        timeout: SHORT,
    };
    assert_eq!(opener.openings(), vec![asked]);
}

#[test]
fn a_composite_panel_keeps_one_journal_for_all_its_channels() {
    let panel = FakeDevice::new();
    let mut opener = FakeOpener::new();
    opener.set_device("panel", panel.clone());
    let settings = SerialSettings::new(115_200).with_dtr_rts();
    let mut hid = opener
        .open_hid(&info(TransportKind::Hid, "panel"), SHORT)
        .ok()
        .unwrap();
    let serial = opener.open_serial(&info(TransportKind::Serial, "panel"), &settings, SHORT);
    drop(serial.ok().unwrap());
    let scsi = opener.open_scsi(&info(TransportKind::Scsi, "panel"), SHORT);
    drop(scsi.ok().unwrap());
    hid.write_report(ReportId::Unnumbered, &[1], SHORT).unwrap();
    drop(hid);
    let report = Operation::HidWrite {
        id: ReportId::Unnumbered,
        data: vec![1],
    };
    assert_eq!(
        panel.operations(),
        vec![
            Operation::Opened(TransportKind::Hid),
            Operation::Opened(TransportKind::Serial),
            Operation::Closed(TransportKind::Serial),
            Operation::Opened(TransportKind::Scsi),
            Operation::Closed(TransportKind::Scsi),
            report,
            Operation::Closed(TransportKind::Hid),
        ]
    );
    assert_eq!(opener.openings()[1].settings, Some(settings));
}

#[test]
fn an_opening_can_fail_and_be_tried_again() {
    let clock = FakeClock::new();
    let panel = FakeDevice::new();
    let mut opener = FakeOpener::with_clock(clock.clone());
    opener.set_device("usb-1", panel.clone());
    let device = info(TransportKind::Bulk, "usb-1");
    let handle = opener.clone();
    let mut open = |info: &DeviceInfo| opener.open_bulk(info, 0, SHORT).err();
    let faults = [
        TransportError::AccessDenied,
        TransportError::Disconnected,
        TransportError::Unsupported,
        TransportError::Timeout { transferred: 0 },
    ];
    for fault in faults {
        handle.fail_next(fault.clone());
        assert_eq!(open(&device), Some(fault));
    }
    assert_eq!(ip_transport::Clock::now(&clock), Duration::from_millis(100));
    let absent = info(TransportKind::Bulk, "usb-2");
    assert_eq!(open(&absent), Some(TransportError::Disconnected));
    panel.disconnect();
    assert_eq!(open(&device), Some(TransportError::Disconnected));
    panel.reconnect();
    assert_eq!(open(&device), None);
    assert_eq!(handle.openings().len(), 7);
}
