//! Flushing and the write with a pending read. The flush is
//! `UsbEndpointReader.ReadFlush` of LibUsbDotNet 2.2.75, which the exchanges of
//! the C# call (`_reader.ReadFlush()`, `TuringDevice.cs:344`, `:419`,
//! `LianLiUsbScreenDevice.cs:249`): its IL is observed by `tools/oracle/usbflush`.
//! The pending read is deduced from reading the C#.

use std::time::Duration;

use ip_transport::{
    BulkRead, BulkTransport, BulkWrite, Clock, FakeClock, FakeDevice, InEndpoint, Operation,
    OutEndpoint, Timeout, TransportError,
};

const OUT: OutEndpoint = OutEndpoint::new(0x02);
const IN: InEndpoint = InEndpoint::new(0x82);
const SHORT: Timeout = Timeout::from_millis(100);
const FLUSH_READ: Operation = Operation::BulkRead {
    endpoint: IN,
    capacity: 64,
};

// Observed in the IL: reads of 64 bytes with 10 ms until one fails; an empty
// read is not a failure.
#[test]
fn drain_reads_until_a_read_fails() {
    let mut device = FakeDevice::new();
    device.push_read(&[7; 512]);
    device.push_read(&[]);
    device.push_read(&[1; 3]);
    assert_eq!(device.drain(IN), Ok(515));
    assert_eq!(device.remaining_replies(), 0);
    assert_eq!(device.operations(), vec![FLUSH_READ; 11]);
    let deadline = Some(Timeout::from_millis(10));
    assert_eq!(device.records()[0].timeout, deadline);
}

#[test]
fn drain_stops_after_129_reads() {
    let mut device = FakeDevice::new();
    for _ in 0..130 {
        device.push_read(&[1]);
    }
    assert_eq!(device.drain(IN), Ok(129));
    assert_eq!(device.remaining_replies(), 1);
}

// Observed in the IL: `ReadFlush` always returns `ErrorCode.None`. The only
// error kept is the one a driver cannot go on after.
#[test]
fn drain_keeps_errors_to_itself_unless_the_device_is_gone() {
    let mut device = FakeDevice::new();
    device.push_read(&[1]);
    device.push_read_error(TransportError::Stalled);
    device.push_read(&[2]);
    assert_eq!(device.drain(IN), Ok(1));
    assert_eq!(device.remaining_replies(), 1);
    // What a read moved before its deadline is lost, so it is counted.
    let mut slow = FakeDevice::new();
    slow.push_read(&[1, 2, 3]);
    slow.push_read_error(TransportError::Timeout { transferred: 5 });
    assert_eq!(slow.drain(IN), Ok(8));
    device.disconnect();
    assert_eq!(device.drain(IN), Err(TransportError::Disconnected));
}

fn exchange(
    device: &mut FakeDevice,
    buffer: &mut [u8],
    lead: Duration,
) -> Result<Result<usize, TransportError>, TransportError> {
    let write = BulkWrite {
        endpoint: OUT,
        data: &[2, 0xff],
        timeout: SHORT,
    };
    let read = BulkRead {
        endpoint: IN,
        buffer,
        timeout: SHORT,
        lead,
    };
    device.write_with_pending_read(write, read)
}

// Ali posts the read 50 ms before the init write
// (`ThermalrightPanelDeviceTask.cs:1490-1498`).
#[test]
fn a_pending_read_is_posted_before_the_write() {
    let clock = FakeClock::new();
    let mut device = FakeDevice::with_clock(clock.clone());
    device.push_read(&[3]);
    let lead = Duration::from_millis(50);
    assert_eq!(exchange(&mut device, &mut [0; 16], lead), Ok(Ok(1)));
    let posted = Operation::PendingRead {
        endpoint: IN,
        capacity: 16,
    };
    let written = Operation::BulkWrite {
        endpoint: OUT,
        data: vec![2, 0xff],
    };
    assert_eq!(device.operations(), vec![posted, written]);
    assert_eq!(device.records()[1].at, lead);
    // Its deadline runs from the posting, as `Read(..., 10000)` of
    // `:1492` does while the C# waits: the lead is not added to it.
    let silent = Ok(Err(TransportError::Timeout { transferred: 0 }));
    let posted_at = clock.now();
    assert_eq!(exchange(&mut device, &mut [0; 16], lead), silent);
    assert_eq!(clock.now() - posted_at, SHORT.as_duration());
}

// LY, LY1 and Ali post the read together with the init write
// (`ThermalrightPanelDeviceTask.cs:992-1005`, `:1301`, `:1490`).
#[test]
fn a_write_with_a_pending_read_tells_the_two_failures_apart() {
    let mut device = FakeDevice::new();
    let mut buffer = [0; 16];
    let none = Duration::ZERO;
    device.push_read(&[3]);
    assert_eq!(exchange(&mut device, &mut buffer, none), Ok(Ok(1)));
    let silent = Ok(Err(TransportError::Timeout { transferred: 0 }));
    assert_eq!(exchange(&mut device, &mut buffer, none), silent);
    let short = TransportError::ShortWrite {
        expected: 2,
        written: 1,
    };
    device.fail_write(0, short.clone());
    device.push_read(&[3]);
    assert_eq!(exchange(&mut device, &mut buffer, none), Err(short));
    assert_eq!(device.remaining_replies(), 1, "the read is cancelled");
}
