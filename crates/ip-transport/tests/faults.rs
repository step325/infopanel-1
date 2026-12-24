//! Errors, short writes and unplugging simulated by the fake.

use ip_transport::{
    BulkTransport, Endpoint, FakeDevice, InEndpoint, OutEndpoint, SerialSettings, SerialTransport,
    Timeout, TransportError,
};

const OUT: OutEndpoint = OutEndpoint::new(0x01);
const IN: InEndpoint = InEndpoint::new(0x81);
const SHORT: Timeout = Timeout::from_millis(100);

#[test]
fn a_chosen_write_fails_and_the_next_one_works_again() {
    let mut device = FakeDevice::new();
    let short = TransportError::ShortWrite {
        expected: 2,
        written: 1,
    };
    device.fail_write(1, short.clone());
    assert_eq!(device.write(OUT, &[1, 2], SHORT), Ok(()));
    assert_eq!(device.write(OUT, &[1, 2], SHORT), Err(short));
    assert_eq!(device.write(OUT, &[1, 2], SHORT), Ok(()));
    assert_eq!(device.sent().len(), 3, "failed attempts are recorded too");
}

#[test]
fn queued_write_faults_follow_each_other() {
    let mut device = FakeDevice::new();
    device.fail_write(1, TransportError::Stalled);
    device.fail_write(0, TransportError::AccessDenied);
    assert_eq!(device.write(OUT, &[1], SHORT), Ok(()));
    assert_eq!(device.write(OUT, &[1], SHORT), Err(TransportError::Stalled));
    assert_eq!(
        device.write(OUT, &[1], SHORT),
        Err(TransportError::AccessDenied)
    );
}

#[test]
fn an_unplugged_device_refuses_everything_until_it_is_back() {
    let mut device = FakeDevice::new();
    device.push_read(&[1]);
    device.disconnect();
    let gone = Err(TransportError::Disconnected);
    assert_eq!(device.write(OUT, &[1], SHORT), gone);
    assert_eq!(device.write_zlp(OUT, SHORT), gone);
    assert_eq!(device.clear_halt(Endpoint::In(IN), SHORT), gone);
    assert_eq!(device.configure(&SerialSettings::new(9600), SHORT), gone);
    assert_eq!(
        device.read(IN, &mut [0; 1], SHORT),
        Err(TransportError::Disconnected)
    );
    device.reconnect();
    assert_eq!(device.read(IN, &mut [0; 1], SHORT), Ok(1));
}

#[test]
fn a_disconnection_met_during_a_transfer_stays() {
    let mut device = FakeDevice::new();
    device.fail_write(1, TransportError::Disconnected);
    assert_eq!(device.write(OUT, &[1], SHORT), Ok(()));
    assert_eq!(
        device.write(OUT, &[1], SHORT),
        Err(TransportError::Disconnected)
    );
    assert_eq!(
        device.write(OUT, &[1], SHORT),
        Err(TransportError::Disconnected)
    );
}

#[test]
fn errors_say_what_happened() {
    let timeout = TransportError::Timeout { transferred: 0 };
    assert_eq!(timeout.to_string(), "deadline expired after 0 bytes");
    let sense = TransportError::ScsiStatus {
        status: 2,
        sense_key: 5,
        asc: 0x24,
        ascq: 0,
    };
    assert_eq!(sense.to_string(), "SCSI status 0x02, sense 0x5/0x24/0x00");
}
