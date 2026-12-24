//! Bulk transport against the fake. No oracle: this crate builds no packet of
//! its own.

use std::time::Duration;

use ip_transport::{
    BulkTransport, ControlKind, ControlRequest, Endpoint, EndpointInfo, FakeClock, FakeDevice,
    InEndpoint, Operation, OutEndpoint, Recipient, Timeout, TransferType, TransportError,
};

const OUT: OutEndpoint = OutEndpoint::new(0x02);
const IN: InEndpoint = InEndpoint::new(0x82);
const SHORT: Timeout = Timeout::from_millis(100);

#[test]
fn a_timeout_is_never_zero_nor_endless() {
    assert_eq!(Timeout::from_millis(0).as_millis(), 1);
    assert_eq!(
        Timeout::from_millis(2000).as_duration(),
        Duration::from_secs(2)
    );
    assert_eq!(Timeout::from_millis(u32::MAX), Timeout::MAX);
    assert_eq!(Timeout::MAX.as_millis(), 60_000);
}

#[test]
fn the_direction_bit_of_an_endpoint_follows_its_type() {
    assert_eq!(OutEndpoint::new(0x82).address(), 0x02);
    assert_eq!(InEndpoint::new(0x02).address(), 0x82);
    assert_eq!(Endpoint::from(IN), Endpoint::In(IN));
    assert_eq!(Endpoint::from(OUT), Endpoint::Out(OUT));
}

#[test]
fn every_operation_is_recorded_in_order_with_its_deadline() {
    let mut device = FakeDevice::new();
    let request = ControlRequest {
        kind: ControlKind::Vendor,
        recipient: Recipient::Interface,
        request: 0x0a,
        value: 0x0102,
        index: 3,
    };
    device.push_read(&[9, 8]);
    device.write(OUT, &[1, 2, 3], SHORT).unwrap();
    device.write_zlp(OUT, SHORT).unwrap();
    device
        .control_out(request, &[4], Timeout::from_millis(7))
        .unwrap();
    let mut buffer = [0; 4];
    assert_eq!(device.control_in(request, &mut buffer, SHORT), Ok(2));
    device.clear_halt(OUT.into(), SHORT).unwrap();
    assert_eq!(buffer, [9, 8, 0, 0]);
    assert_eq!(
        device.operations(),
        vec![
            Operation::BulkWrite {
                endpoint: OUT,
                data: vec![1, 2, 3]
            },
            Operation::ZeroLengthPacket { endpoint: OUT },
            Operation::ControlOut {
                request,
                data: vec![4]
            },
            Operation::ControlIn {
                request,
                capacity: 4
            },
            Operation::ClearHalt {
                endpoint: OUT.into()
            },
        ]
    );
    let deadline = Some(Timeout::from_millis(7));
    assert_eq!(device.records()[2].timeout, deadline);
    assert_eq!(device.sent(), vec![vec![1, 2, 3], vec![], vec![4]]);
}

#[test]
fn reads_answer_with_the_prepared_replies_and_then_time_out() {
    let mut device = FakeDevice::new();
    device.push_read(&[0x55, 0xaa]);
    let mut buffer = [0; 512];
    assert_eq!(device.read(IN, &mut buffer, SHORT), Ok(2));
    assert_eq!(buffer[..2], [0x55, 0xaa]);
    assert_eq!(device.remaining_replies(), 0);
    assert_eq!(
        device.read(IN, &mut buffer, SHORT),
        Err(TransportError::Timeout { transferred: 0 })
    );
}

// LY1 reads a 512-byte packet with 511 bytes
// (`ThermalrightPanelDeviceTask.cs:1280`). Deduced from the WinUSB
// documentation (partial reads on, auto flush off), not observed.
#[test]
fn a_transfer_longer_than_the_buffer_is_handed_out_in_pieces() {
    let mut device = FakeDevice::new();
    let mut sent = [7; 512];
    sent[511] = 9;
    device.push_read(&sent);
    let mut buffer = [0; 511];
    assert_eq!(device.read(IN, &mut buffer, SHORT), Ok(511));
    assert_eq!(buffer, [7; 511]);
    // The rest belongs to its endpoint: no other read gets it.
    let silent = Err(TransportError::Timeout { transferred: 0 });
    let other = InEndpoint::new(0x81);
    assert_eq!(device.read(other, &mut buffer, SHORT), silent);
    let request = ControlRequest {
        kind: ControlKind::Vendor,
        recipient: Recipient::Device,
        request: 1,
        value: 0,
        index: 0,
    };
    assert_eq!(device.control_in(request, &mut buffer, SHORT), silent);
    assert_eq!(device.read(IN, &mut buffer, SHORT), Ok(1));
    assert_eq!(buffer[0], 9);
    assert_eq!(device.remaining_replies(), 0);
}

// The C# drivers look for their endpoints when they open
// (`ThermalrightPanelDeviceTask.cs:620-650`, `VmaxUsbDevice.cs:164-197`).
#[test]
fn the_endpoints_come_in_descriptor_order() {
    let endpoint = |endpoint, interface| EndpointInfo {
        endpoint,
        interface,
        transfer: TransferType::Bulk,
        max_packet_size: 512,
    };
    let listed = vec![
        endpoint(InEndpoint::new(0x81).into(), 0),
        endpoint(OutEndpoint::new(0x02).into(), 0),
        endpoint(OutEndpoint::new(0x04).into(), 3),
    ];
    let device = FakeDevice::new();
    device.set_endpoints(listed.clone());
    let boxed: Box<dyn BulkTransport> = Box::new(device);
    assert_eq!(boxed.endpoints(), listed);
}

#[test]
fn empty_writes_and_empty_buffers_are_refused() {
    let mut device = FakeDevice::new();
    let refused = |result: Result<(), TransportError>| {
        matches!(result, Err(TransportError::InvalidRequest(_)))
    };
    assert!(refused(device.write(OUT, &[], SHORT)));
    assert!(refused(device.read(IN, &mut [], SHORT).map(|_| ())));
}

#[test]
fn a_timed_out_operation_costs_its_deadline_on_the_fake_clock() {
    let clock = FakeClock::new();
    let mut device = FakeDevice::with_clock(clock.clone());
    device.fail_write(1, TransportError::Timeout { transferred: 0 });
    device.write(OUT, &[1], SHORT).unwrap();
    assert!(device.write(OUT, &[1], Timeout::from_millis(2000)).is_err());
    assert!(device.read(IN, &mut [0; 1], SHORT).is_err());
    assert_eq!(device.records()[2].at, Duration::from_millis(2000));
    assert_eq!(
        ip_transport::Clock::now(&clock),
        Duration::from_millis(2100)
    );
}

#[test]
fn the_drivers_can_use_it_as_a_trait_object_on_another_thread() {
    let device = FakeDevice::new();
    let mut boxed: Box<dyn BulkTransport> = Box::new(device.clone());
    std::thread::spawn(move || boxed.write(OUT, &[7], SHORT))
        .join()
        .unwrap()
        .unwrap();
    assert_eq!(device.sent(), vec![vec![7]]);
}
