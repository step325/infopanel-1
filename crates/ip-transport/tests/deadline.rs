//! Calls that the system library gives no deadline, run with one.

use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use ip_transport::deadline::{Guarded, lend, limit, send_all, within};
use ip_transport::{Timeout, TransportError};

const SHORT: Timeout = Timeout::from_millis(20);
const LONG: Timeout = Timeout::from_millis(5000);

/// A call that returns only when the test lets it.
fn stuck(gate: Receiver<()>) -> Result<(), TransportError> {
    let _ = gate.recv();
    Ok(())
}

#[test]
fn a_call_that_returns_gives_its_answer() {
    let mut device = Guarded::new(vec![1u8]);
    let added = device.run(LONG, |bytes| {
        bytes.push(2);
        Ok(bytes.clone())
    });
    assert_eq!(added, Ok(vec![1, 2]));
    assert_eq!(within(LONG, || Ok(3)), Ok(3));
}

#[test]
fn a_call_past_the_deadline_ends_the_device() {
    let (open, gate) = channel();
    let mut device = Guarded::new(());
    let started = Instant::now();
    let late = device.run(SHORT, move |()| stuck(gate));
    assert_eq!(late, Err(TransportError::Timeout { transferred: 0 }));
    assert_eq!(
        device.run(LONG, |()| Ok(())),
        Err(TransportError::Disconnected)
    );
    // Dropping does not wait for the call that never returns.
    drop(device);
    assert!(started.elapsed() < Duration::from_secs(4));
    drop(open);
}

#[test]
fn a_free_call_past_the_deadline_is_left_behind() {
    let (open, gate) = channel();
    let late = within(SHORT, move || stuck(gate));
    assert_eq!(late, Err(TransportError::Timeout { transferred: 0 }));
    drop(open);
}

#[test]
fn dropping_an_idle_device_closes_it_before_returning() {
    struct Closes(std::sync::mpsc::Sender<()>);
    impl Drop for Closes {
        fn drop(&mut self) {
            std::thread::sleep(Duration::from_millis(50));
            let _ = self.0.send(());
        }
    }
    let (closed, seen) = channel();
    drop(Guarded::new(Closes(closed)));
    assert_eq!(seen.try_recv(), Ok(()));
}

#[test]
fn a_message_goes_in_pieces_until_all_of_it_has_left() {
    let mut taken = Vec::new();
    let sent = send_all(&[1, 2, 3, 4, 5], LONG, |rest, _| {
        let n = rest.len().min(2);
        taken.extend_from_slice(&rest[..n]);
        Ok(n)
    });
    assert_eq!(sent, Ok(()));
    assert_eq!(taken, [1, 2, 3, 4, 5]);
}

#[test]
fn a_port_that_takes_nothing_more_says_how_much_left() {
    let mut first = true;
    let sent = send_all(&[0; 10], SHORT, |_, _| {
        Ok(if std::mem::take(&mut first) { 4 } else { 0 })
    });
    assert_eq!(sent, Err(TransportError::Timeout { transferred: 4 }));
}

#[test]
fn a_failed_piece_that_follows_others_does_not_say_how_much_left() {
    let mut first = true;
    let sent = send_all(&[0; 10], LONG, |_, _| {
        if std::mem::take(&mut first) {
            return Ok(4);
        }
        Err(TransportError::System("broken".to_owned()))
    });
    assert_eq!(sent, Err(TransportError::System("broken".to_owned())));
    let late = send_all(&[0; 10], LONG, |_, _| {
        Err(TransportError::Timeout { transferred: 0 })
    });
    assert_eq!(late, Err(TransportError::Timeout { transferred: 0 }));
}

// A read with no report is a timeout of the call itself: the device stays.
#[test]
fn a_timeout_the_call_itself_reports_does_not_end_the_device() {
    let mut device = Guarded::new(());
    let silent = device.run(LONG, |()| {
        Err::<(), _>(TransportError::Timeout { transferred: 0 })
    });
    assert_eq!(silent, Err(TransportError::Timeout { transferred: 0 }));
    assert_eq!(device.run(LONG, |()| Ok(1)), Ok(1));
}

// `DeviceOpener`: an unplugged device answers `Disconnected` for good.
#[test]
fn a_disconnected_device_stays_disconnected_and_is_still_closed() {
    let mut device = Guarded::new(());
    let gone = device.run(LONG, |()| Err::<(), _>(TransportError::Disconnected));
    assert_eq!(gone, Err(TransportError::Disconnected));
    assert_eq!(
        device.run(LONG, |()| Ok(1)),
        Err(TransportError::Disconnected)
    );
}

// The margin is added after the deadline, so that the longest one keeps it.
#[test]
fn the_margin_of_a_call_is_not_cut_with_its_deadline() {
    let margin = Duration::from_millis(500);
    let longest = limit(Timeout::MAX, margin);
    assert_eq!(longest, Duration::from_millis(60_500));
    let mut device = Guarded::new(());
    let slow = device.run_beyond(SHORT, margin, |()| {
        std::thread::sleep(Duration::from_millis(100));
        Ok(1)
    });
    assert_eq!(slow, Ok(1));
}

#[test]
fn what_is_lent_comes_back_with_the_answer() {
    let failed = TransportError::Stalled;
    let (item, outcome) = lend(vec![1u8], LONG, move |bytes| {
        bytes.push(2);
        Err::<(), _>(failed)
    });
    assert_eq!(item, Some(vec![1, 2]));
    assert_eq!(outcome, Err(TransportError::Stalled));
}

#[test]
fn what_is_lent_to_a_late_call_is_lost() {
    let (open, gate) = channel();
    let (item, outcome) = lend((), SHORT, move |()| stuck(gate));
    assert_eq!(item, None);
    assert_eq!(outcome, Err(TransportError::Timeout { transferred: 0 }));
    drop(open);
}
