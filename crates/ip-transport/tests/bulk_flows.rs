//! Flushing and the write with a pending read, built on read and write. No
//! oracle: the shapes are deduced from reading the C#.

use ip_transport::{
    BulkRead, BulkTransport, BulkWrite, FakeDevice, InEndpoint, Operation, OutEndpoint, Timeout,
    TransportError,
};

const OUT: OutEndpoint = OutEndpoint::new(0x02);
const IN: InEndpoint = InEndpoint::new(0x82);
const SHORT: Timeout = Timeout::from_millis(100);

// `TuringDevice.ReadFlush` (`TuringDevice.cs:439-466`): reads of 512 bytes until
// one times out or is empty, five at most. Deduced from reading.
#[test]
fn drain_discards_until_the_device_is_silent() {
    let mut device = FakeDevice::new();
    device.push_read(&[0; 512]);
    device.push_read(&[0; 3]);
    assert_eq!(device.drain(IN, SHORT, 5), Ok(515));
    assert_eq!(device.operations().len(), 3);
    assert_eq!(
        device.operations()[0],
        Operation::BulkRead {
            endpoint: IN,
            capacity: 512
        }
    );
}

#[test]
fn drain_stops_at_its_read_limit_and_on_an_empty_read() {
    let mut device = FakeDevice::new();
    for _ in 0..3 {
        device.push_read(&[1]);
    }
    assert_eq!(device.drain(IN, SHORT, 2), Ok(2));
    assert_eq!(device.remaining_replies(), 1);
    device.drain(IN, SHORT, 1).unwrap();
    device.push_read(&[]);
    device.push_read(&[1]);
    assert_eq!(device.drain(IN, SHORT, 5), Ok(0));
    assert_eq!(device.remaining_replies(), 1);
}

#[test]
fn drain_reports_errors_other_than_silence() {
    let mut device = FakeDevice::new();
    device.push_read_error(TransportError::Stalled);
    assert_eq!(device.drain(IN, SHORT, 5), Err(TransportError::Stalled));
}

// LY, LY1 and Ali post the read together with the init write
// (`ThermalrightPanelDeviceTask.cs:992-1005`, `:1301`, `:1490`).
#[test]
fn a_write_with_a_pending_read_tells_the_two_failures_apart() {
    let mut device = FakeDevice::new();
    let mut buffer = [0; 16];
    let mut exchange = |device: &mut FakeDevice| {
        let write = BulkWrite {
            endpoint: OUT,
            data: &[2, 0xff],
            timeout: SHORT,
        };
        let read = BulkRead {
            endpoint: IN,
            buffer: &mut buffer,
            timeout: SHORT,
        };
        device.write_with_pending_read(write, read)
    };
    device.push_read(&[3]);
    assert_eq!(exchange(&mut device), Ok(Ok(1)));
    assert_eq!(
        exchange(&mut device),
        Ok(Err(TransportError::Timeout { transferred: 0 }))
    );
    device.fail_write(0, TransportError::Stalled);
    device.push_read(&[3]);
    assert_eq!(exchange(&mut device), Err(TransportError::Stalled));
    assert_eq!(device.remaining_replies(), 1);
}
