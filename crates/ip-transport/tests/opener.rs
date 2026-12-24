//! Opening devices and closing them. No oracle: no packet is built here. The C#
//! opens inside the drivers (`JonsboMs9132Device.cs:150-195`).

use std::time::Duration;

use ip_transport::{
    BulkTransport, DeviceInfo, DeviceOpener, FakeClock, FakeDevice, FakeOpener, InEndpoint,
    Opening, Operation, OutEndpoint, ReportId, SerialSettings, Timeout, TransportError,
    TransportKind,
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

fn bulk(opener: &mut FakeOpener) -> Result<Box<dyn BulkTransport>, TransportError> {
    let device = info(TransportKind::Bulk, "usb-1");
    opener.open_bulk(&device, 0, SHORT)
}

// A real handle dies with its device: the driver has to open again.
#[test]
fn a_channel_opened_before_unplugging_stays_dead() {
    let panel = FakeDevice::new();
    let mut opener = FakeOpener::new();
    opener.set_device("usb-1", panel.clone());
    let mut old = bulk(&mut opener).ok().unwrap();
    let (out, gone) = (OutEndpoint::new(0x01), Err(TransportError::Disconnected));
    panel.disconnect();
    assert_eq!(old.write(out, &[1], SHORT), gone);
    panel.reconnect();
    assert_eq!(old.write(out, &[1], SHORT), gone);
    assert_eq!(old.drain(InEndpoint::new(0x81)).map(|_| ()), gone);
    let mut new = bulk(&mut opener).ok().unwrap();
    assert_eq!(new.write(out, &[1], SHORT), Ok(()));
    // Closing the dead handle leaves the new one its input.
    panel.push_read(&[1; 2]);
    let endpoint = InEndpoint::new(0x81);
    assert_eq!(new.read(endpoint, &mut [0; 1], SHORT), Ok(1));
    drop(old);
    assert_eq!(new.read(endpoint, &mut [0; 1], SHORT), Ok(1));
    // An unplugging met during a transfer kills the channel too.
    panel.fail_write(0, TransportError::Disconnected);
    assert_eq!(new.write(out, &[1], SHORT), gone);
    panel.reconnect();
    assert_eq!(new.write(out, &[1], SHORT), gone);
}

// LY1 always reads 511 bytes (`ThermalrightPanelDeviceTask.cs:1280`): the last
// byte of the old answer must not be the answer after a restart.
#[test]
fn the_rest_of_a_transfer_does_not_outlive_its_channel() {
    let panel = FakeDevice::new();
    let mut opener = FakeOpener::new();
    opener.set_device("usb-1", panel.clone());
    let (endpoint, mut buffer) = (InEndpoint::new(0x81), [0; 511]);
    let silent = Err(TransportError::Timeout { transferred: 0 });
    let mut first = bulk(&mut opener).ok().unwrap();
    panel.push_read(&[1; 512]);
    assert_eq!(first.read(endpoint, &mut buffer, SHORT), Ok(511));
    drop(first);
    let mut second = bulk(&mut opener).ok().unwrap();
    assert_eq!(second.read(endpoint, &mut buffer, SHORT), silent);
    panel.push_read(&[1; 512]);
    assert_eq!(second.read(endpoint, &mut buffer, SHORT), Ok(511));
    panel.disconnect();
    panel.reconnect();
    let mut third = bulk(&mut opener).ok().unwrap();
    assert_eq!(third.read(endpoint, &mut buffer, SHORT), silent);
}
