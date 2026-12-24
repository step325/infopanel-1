//! Serial port against the fake.

use ip_transport::{
    DeviceInfo, DeviceOpener, FakeDevice, FakeOpener, Operation, SerialSettings, SerialTransport,
    Timeout, TransportError, TransportKind,
};

const SHORT: Timeout = Timeout::from_millis(2000);

// Observed with `tools/oracle/serial` on the library of the C# program: Rev A
// keeps the .NET defaults (DTR and RTS off), Rev B, C and E turn both on.
// The CT21INCH port of the 5" panel is woken with hardware flow control.
#[test]
fn flow_control_is_off_unless_asked_for() {
    let plain = SerialSettings::new(115_200);
    assert!(!plain.rts_cts);
    let flow = plain.with_rts_cts();
    assert!(flow.rts_cts);
    assert_eq!(flow.baud_rate, 115_200);
}

#[test]
fn new_settings_are_the_dotnet_defaults() {
    let rev_a = SerialSettings::new(115_200);
    assert_eq!(
        (rev_a.baud_rate, rev_a.dtr, rev_a.rts),
        (115_200, false, false)
    );
    let rev_c = SerialSettings::new(115_200).with_dtr_rts();
    assert_eq!((rev_c.dtr, rev_c.rts), (true, true));
}

// Deduced from reading `JlSerialDevice.cs:71-78`: 2,000,000 baud, both lines on.
#[test]
fn configuration_writes_and_flushes_are_recorded() {
    let mut port = FakeDevice::new();
    let settings = SerialSettings::new(2_000_000).with_dtr_rts();
    port.configure(&settings, SHORT).unwrap();
    port.discard_input(SHORT).unwrap();
    port.discard_output(SHORT).unwrap();
    port.send(&[0xf0, 0xa5], SHORT).unwrap();
    assert_eq!(
        port.operations(),
        vec![
            Operation::SerialConfigure(settings),
            Operation::DiscardInput,
            Operation::DiscardOutput,
            Operation::SerialWrite(vec![0xf0, 0xa5]),
        ]
    );
    assert_eq!(port.sent(), vec![vec![0xf0, 0xa5]]);
}

#[test]
fn a_stream_keeps_what_does_not_fit_the_buffer() {
    let mut port = FakeDevice::new();
    port.push_read(&[0x55, 0xaa, 0x07]);
    assert_eq!(port.bytes_available(SHORT), Ok(3));
    let mut one = [0; 1];
    assert_eq!(port.receive(&mut one, SHORT), Ok(1));
    assert_eq!(one, [0x55]);
    assert_eq!(port.bytes_available(SHORT), Ok(2));
    let mut rest = [0; 8];
    assert_eq!(port.receive(&mut rest, SHORT), Ok(2));
    assert_eq!(rest[..2], [0xaa, 0x07]);
    assert_eq!(port.bytes_available(SHORT), Ok(0));
    assert_eq!(
        port.receive(&mut rest, SHORT),
        Err(TransportError::Timeout { transferred: 0 })
    );
    // Two prepared replies are two arrivals: the second has not come yet when
    // the first is counted (`JonsboSerialDevice.cs:100-102` polls again).
    port.push_read(b"VMAXB16");
    port.push_read(b"0462*1920");
    assert_eq!(port.bytes_available(SHORT), Ok(7));
    assert_eq!(port.receive(&mut [0; 64], SHORT), Ok(7));
    assert_eq!(port.bytes_available(SHORT), Ok(9));
}

// `DiscardInBuffer` before each handshake (`JonsboSerialDevice.cs:84`): the end
// of an old answer must not be read as the new one.
#[test]
fn discarding_the_input_drops_what_has_already_arrived() {
    let mut port = FakeDevice::new();
    port.push_read(&[1, 2, 3]);
    port.push_read(&[9]);
    assert_eq!(port.receive(&mut [0; 1], SHORT), Ok(1));
    port.discard_input(SHORT).unwrap();
    let mut buffer = [0; 8];
    assert_eq!(port.receive(&mut buffer, SHORT), Ok(1));
    assert_eq!(buffer[0], 9, "the next arrival has not come yet");
    assert_eq!(port.bytes_available(SHORT), Ok(0));
}

// A closed port and an unplugged one lose what the system had buffered.
#[test]
fn what_has_arrived_does_not_outlive_the_port() {
    let panel = FakeDevice::new();
    let mut opener = FakeOpener::new();
    opener.set_device("com", panel.clone());
    let info = DeviceInfo::new(TransportKind::Serial, "com", "com");
    let mut open = || {
        let settings = SerialSettings::new(115_200);
        opener.open_serial(&info, &settings, SHORT).ok().unwrap()
    };
    panel.push_read(&[1, 2, 3]);
    let mut first = open();
    assert_eq!(first.receive(&mut [0; 1], SHORT), Ok(1));
    drop(first);
    assert_eq!(open().bytes_available(SHORT), Ok(0));
    panel.push_read(&[1, 2, 3]);
    let mut second = open();
    assert_eq!(second.receive(&mut [0; 1], SHORT), Ok(1));
    panel.push_read(&[4]);
    panel.disconnect();
    panel.reconnect();
    let mut buffer = [0; 8];
    assert_eq!(open().receive(&mut buffer, SHORT), Ok(1));
    assert_eq!(buffer[0], 4);
}
