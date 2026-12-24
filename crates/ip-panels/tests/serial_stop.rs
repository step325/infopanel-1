//! A stop in the middle of a picture. The protocols cannot resynchronize: a
//! panel left waiting takes the commands as pixels. The C# finishes the picture
//! before `ScreenOff` (`TuringPanelSerialTask.cs:111-207`, deduced); the ceiling
//! on that is ours. The nearest,
//! `serial_driver.rs::no_message_starts_once_the_exit_budget_of_a_stop_is_spent`,
//! stops before the first byte; what follows a cut is in `serial_cut.rs`. The
//! lengths of the whole pictures are those of the sessions observed by
//! `tools/oracle/turing-serial`.
#![cfg(feature = "turing-serial")]
#![allow(clippy::unwrap_used, reason = "helpers of the tests")]

mod serial_bench;

use std::time::Duration;

use ip_frame::{AlphaType, Frame, PixelFormat};
use ip_panels::turing_serial::{self, TuringSerialModel};
use ip_panels::{PanelDriver, PanelError, PanelSession, PanelSettings};
use ip_transport::Clock;
use serial_bench::{Bench, Speed, black, greeting};

const A: TuringSerialModel = TuringSerialModel::Turing35;
const C: TuringSerialModel = TuringSerialModel::Rev5Inch;
const E: TuringSerialModel = TuringSerialModel::Rev8Inch;
const WHOLE_A: usize = 307_206;
const WHOLE_C: usize = 1_543_000;
const WHOLE_E: usize = 3_702_000;
const CEILING: Duration = Duration::from_secs(30);

fn bytes(bench: &Bench) -> usize {
    bench.port.sent().iter().map(Vec::len).sum()
}

fn send_black(bench: &Bench, session: &mut dyn PanelSession) -> Result<(), PanelError> {
    let (width, height) = bench.model.size();
    session.send(&black(width, height), bench.context())
}

fn open_at(bench: &Bench, driver: &mut dyn PanelDriver) -> Box<dyn PanelSession> {
    bench.greet(greeting(bench.model));
    driver
        .open(PanelSettings::default(), bench.context())
        .ok()
        .unwrap()
}

// A port takes the first writes into its buffer at once and then slows down to
// the line, so the speed seen at the stop says nothing about what is left.
#[test]
fn a_stop_lets_the_picture_under_way_reach_a_slow_panel_whole() {
    let at = Speed::writes_at;
    let buffered = |bytes| Speed::slowing(1_000_000_000, bytes, 40_000);
    let cases = [
        // 115200 baud: 26.7 s for the one message of the whole picture.
        (A, at(11_520), 100, WHOLE_A, 6),
        (A, at(60_000), 100, WHOLE_A, 6),
        (C, at(400_000), 100, WHOLE_C, 250),
        (E, at(1_000_000), 100, WHOLE_E, 250),
        (A, buffered(16_390), 1, WHOLE_A, 6),
        (A, buffered(16_390), 300, WHOLE_A, 6),
        (A, buffered(65_536), 1500, WHOLE_A, 6),
    ];
    for (model, speed, stop_after, whole, off) in cases {
        let bench = Bench::new(model);
        let mut driver = bench.driver_at(speed);
        let mut session = open_at(&bench, &mut driver);
        let instant = bench.clock.now() + Duration::from_millis(stop_after);
        bench.clock.stop_at(instant, &bench.stop);
        let before = bytes(&bench);
        let sent = send_black(&bench, session.as_mut());
        // Questions that follow the picture may find the budget spent.
        assert!(
            matches!(sent, Ok(()) | Err(PanelError::Stopped)),
            "{sent:?}"
        );
        assert_eq!(
            bytes(&bench) - before,
            whole,
            "{model:?} after {stop_after}"
        );
        session.close(&bench.context().farewell()).unwrap();
        assert_eq!(bytes(&bench) - before, whole + off);
    }
}

/// Stops a picture to a panel that slows to `then` bytes a second, and checks
/// that it is given up and not told to switch off. Returns the time taken.
fn given_up_at(then: u64) -> Duration {
    let bench = Bench::new(C);
    let mut driver = bench.driver_at(Speed::slowing(1_000_000, 100_000, then));
    let mut session = open_at(&bench, &mut driver);
    let started = bench.clock.now();
    bench
        .clock
        .stop_at(started + Duration::from_millis(50), &bench.stop);
    let before = bytes(&bench);
    let sent = send_black(&bench, session.as_mut());
    let took = bench.clock.now() - started;
    let left = WHOLE_C - (bytes(&bench) - before);
    assert_eq!(sent, Err(PanelError::Unfinished(left)));
    let closed = session.close(&bench.context().farewell());
    assert_eq!(closed, Err(PanelError::Unfinished(left)));
    assert_eq!(bytes(&bench) - before, WHOLE_C - left);
    took
}

#[test]
fn a_panel_that_stops_keeping_up_is_given_up_at_the_first_late_write() {
    assert!(given_up_at(10) < Duration::from_secs(5));
}

// Every write is in time, but the whole would take almost five minutes.
#[test]
fn a_panel_too_slow_to_finish_is_given_up_at_the_ceiling() {
    let took = given_up_at(5_000);
    let limit = CEILING..CEILING + Duration::from_secs(1);
    assert!(limit.contains(&took), "{took:?}");
    assert!(took < turing_serial::STOP_LIMIT);
}

// The exit budget only says whether a message may start: cut to what is left of
// it, the first write would give up a sound panel.
#[test]
fn a_message_that_starts_late_in_the_exit_budget_has_the_whole_deadline() {
    let bench = Bench::new(C);
    // 2.5 ms for each block of 250 bytes.
    let mut driver = bench.driver_at(Speed::writes_at(100_000));
    let mut session = open_at(&bench, &mut driver);
    bench.stop.stop();
    let mut context = bench.context();
    context.exit_budget = Duration::from_millis(1);
    let before = bytes(&bench);
    let sent = session.send(&black(800, 480), context);
    assert!(
        matches!(sent, Ok(()) | Err(PanelError::Stopped)),
        "{sent:?}"
    );
    assert_eq!(bytes(&bench) - before, WHOLE_C);
}

/// A black picture of the 3.5" with two pixels far apart changed.
fn two_dots() -> Frame {
    let mut data = [0, 0, 0, 255].repeat(320 * 480);
    data[0] = 255;
    data[(300 * 320 + 200) * 4] = 255;
    let (format, alpha) = (PixelFormat::Bgra8888, AlphaType::Premultiplied);
    Frame::new(320, 480, format, alpha, data).unwrap()
}

#[test]
fn a_stop_between_the_rectangles_of_an_update_leaves_each_one_whole() {
    // A rectangle of 20x20 pixels and its header, at 1000 bytes a second.
    const RECT: usize = 6 + 800;
    let cases = [(3000, 2, Ok(())), (500, 1, Err(PanelError::Stopped))];
    for (budget, rects, outcome) in cases {
        let bench = Bench::new(A);
        // At once for the opening and the first picture.
        let mut driver = bench.driver_at(Speed::slowing(1_000_000_000, 12 + WHOLE_A, 1000));
        let mut session = open_at(&bench, &mut driver);
        send_black(&bench, session.as_mut()).unwrap();
        let at = bench.clock.now() + Duration::from_millis(3);
        bench.clock.stop_at(at, &bench.stop);
        let mut context = bench.context();
        context.exit_budget = Duration::from_millis(budget);
        let before = bytes(&bench);
        assert_eq!(session.send(&two_dots(), context), outcome);
        assert_eq!(bytes(&bench) - before, rects * RECT);
        session.close(&bench.context().farewell()).unwrap();
        assert_eq!(bytes(&bench) - before, rects * RECT + 6);
    }
}
