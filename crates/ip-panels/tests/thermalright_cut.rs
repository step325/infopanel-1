//! Interrupted transfers (decision in PIANO.md): at a stop the message under
//! way is finished; a write that fails inside it ends the session and nothing
//! more is written. The nearest, `serial_cut.rs` and `serial_stop.rs`, hold the
//! same rule for the serial ports and their exit sequences.
#![cfg(feature = "thermalright")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod tr;

use std::time::Duration;

use ip_panels::{PanelDriver, PanelError, PanelSession, PanelSettings};
use ip_transport::{Clock, TransportError};
use tr::{Bench, SlowOpener, fitting};

/// 8 reports of 512 bytes on a Trofeo Vision.
const PICTURE: usize = 4000;
const TIMED_OUT: TransportError = TransportError::Timeout { transferred: 0 };

/// HID, HID switched to bulk, ChiZhu.
fn benches() -> [Bench; 3] {
    let hid = Bench::trofeo("TrofeoVision");
    let bulk = Bench::trofeo("TrofeoVision").with_bulk(&[vec![0x02]]);
    [hid, bulk, Bench::chizhu(None)]
}

fn send(bench: &Bench, session: &mut dyn PanelSession) -> Result<(), PanelError> {
    let picture = fitting(session, [0; 3]);
    session.send(&picture, bench.context())
}

/// A session whose writes take `per_write`.
fn slow(bench: &Bench, per_write: Duration) -> Box<dyn PanelSession> {
    bench.encoder.sized(PICTURE);
    bench.panel.push_read(&tr::trofeo_reply(0x77));
    let mut links = bench.links();
    links.opener = Box::new(SlowOpener {
        inner: bench.opener.clone(),
        clock: bench.clock.clone(),
        per_write,
    });
    let mut driver = bench.driver_with(links);
    let settings = PanelSettings::default();
    driver.open(settings, bench.context()).ok().unwrap()
}

#[test]
fn a_stop_lets_the_picture_under_way_leave_whole() {
    for bench in [
        Bench::trofeo("TrofeoVision"),
        Bench::trofeo("TrofeoVision").with_bulk(&[vec![2]]),
    ] {
        let mut session = slow(&bench, Duration::from_millis(100));
        let before = bench.panel.sent().len();
        let soon = bench.clock.now() + Duration::from_millis(150);
        bench.clock.stop_at(soon, &bench.stop);
        send(&bench, session.as_mut()).unwrap();
        assert!(bench.stop.is_stopped());
        assert_eq!(bench.panel.sent().len() - before, 8);
        session.close(&bench.context().farewell()).unwrap();
        assert_eq!(bench.panel.sent().len() - before, 8);
    }
}

#[test]
fn a_picture_that_trickles_past_the_ceiling_of_a_stop_is_given_up() {
    let bench = Bench::trofeo("TrofeoVision");
    // 8 reports of 4.9 s, each within its 5 s. The stop is raised during the
    // first; the 30 s run from the second, and leave the eighth 600 ms.
    let mut session = slow(&bench, Duration::from_millis(4900));
    let before = bench.panel.sent().len();
    let soon = bench.clock.now() + Duration::from_millis(100);
    bench.clock.stop_at(soon, &bench.stop);
    let error = send(&bench, session.as_mut()).err().unwrap();
    assert_eq!(error, PanelError::Unfinished(512));
    assert_eq!(bench.panel.sent().len() - before, 7);
}

#[test]
fn a_write_that_fails_inside_a_picture_ends_the_writing_on_that_connection() {
    for bench in [
        Bench::trofeo("TrofeoVision"),
        Bench::trofeo("TrofeoVision").with_bulk(&[vec![2]]),
    ] {
        bench.encoder.sized(PICTURE);
        let mut session = bench.greeted();
        bench.panel.fail_write(2, TIMED_OUT);
        let error = send(&bench, session.as_mut()).err().unwrap();
        assert_eq!(error, PanelError::Unfinished(6 * 512));
        let sent = bench.panel.sent().len();
        assert_eq!(send(&bench, session.as_mut()), Err(error));
        session.close(&bench.context().farewell()).unwrap();
        assert_eq!(bench.panel.sent().len(), sent);
    }
}

#[test]
fn a_failure_that_does_not_tell_what_left_is_reported_as_it_is() {
    for bench in benches() {
        bench.encoder.sized(PICTURE);
        let mut session = bench.greeted();
        let failure = TransportError::System("gone wrong".to_owned());
        bench.panel.fail_write(0, failure.clone());
        let error = PanelError::Transport(failure);
        assert_eq!(send(&bench, session.as_mut()), Err(error.clone()));
        let sent = bench.panel.sent().len();
        assert_eq!(send(&bench, session.as_mut()), Err(error));
        assert_eq!(bench.panel.sent().len(), sent);
    }
}

#[test]
fn a_first_write_that_moved_nothing_is_a_failure_of_the_transport() {
    for bench in benches() {
        bench.encoder.sized(PICTURE);
        let mut session = bench.greeted();
        bench.panel.fail_write(0, TIMED_OUT);
        let error = PanelError::Transport(TIMED_OUT);
        assert_eq!(send(&bench, session.as_mut()), Err(error.clone()));
        let sent = bench.panel.sent().len();
        assert_eq!(send(&bench, session.as_mut()), Err(error));
        assert_eq!(bench.panel.sent().len(), sent);
    }
}

#[test]
fn the_one_transfer_of_a_chizhu_picture_and_its_empty_packet() {
    let bench = Bench::chizhu(None);
    bench.encoder.sized(448);
    let mut session = bench.greeted();
    let short = TransportError::ShortWrite {
        expected: 512,
        written: 100,
    };
    bench.panel.fail_write(0, short);
    let error = send(&bench, session.as_mut()).err().unwrap();
    assert_eq!(error, PanelError::Unfinished(412));

    // The picture has arrived whole: as the C# (`out _`, `TDT:866-867`), the
    // outcome of the empty packet is not looked at.
    let bench = Bench::chizhu(None);
    bench.encoder.sized(448);
    let mut session = bench.greeted();
    bench.panel.fail_write(1, TIMED_OUT);
    assert_eq!(send(&bench, session.as_mut()), Ok(()));
    assert_eq!(send(&bench, session.as_mut()), Ok(()));

    let bench = Bench::chizhu(None);
    bench.encoder.sized(448);
    let mut session = bench.greeted();
    bench.panel.fail_write(1, TransportError::Disconnected);
    let gone = PanelError::Transport(TransportError::Disconnected);
    assert_eq!(send(&bench, session.as_mut()), Err(gone));
}

#[test]
fn the_next_opening_starts_with_the_init_and_pads_nothing() {
    for bench in benches() {
        bench.encoder.sized(PICTURE);
        let mut session = bench.greeted();
        let init = bench.panel.sent();
        let part = TransportError::Timeout { transferred: 96 };
        bench.panel.fail_write(0, part);
        let error = send(&bench, session.as_mut()).err().unwrap();
        assert!(matches!(error, PanelError::Unfinished(_)), "{error:?}");
        drop(session);
        let before = bench.panel.sent().len();
        drop(bench.greeted());
        assert_eq!(bench.panel.sent()[before..], init[..]);
    }
}

#[test]
fn a_failed_write_of_the_hid_init_is_tried_again_only_if_nothing_left() {
    let bench = Bench::trofeo("TrofeoVision");
    bench.panel.fail_write(0, TIMED_OUT);
    drop(bench.greeted());
    assert_eq!(bench.panel.sent().len(), 2);

    let bench = Bench::trofeo("TrofeoVision");
    let part = TransportError::Timeout { transferred: 96 };
    bench.panel.fail_write(0, part);
    assert_eq!(bench.open().err(), Some(PanelError::Unfinished(416)));
    assert_eq!(bench.panel.sent().len(), 1);
}
