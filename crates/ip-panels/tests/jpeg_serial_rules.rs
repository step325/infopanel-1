//! Brightness, limit of size, failed writes and stops.

#![cfg(feature = "jpeg-serial")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod js;

use std::time::Duration;

use ip_frame::JpegError;
use ip_panels::jpeg_serial::{JpegSerialModel, jl_command, jl_envelope};
use ip_panels::{ExitBudget, PanelError, PanelSession};
use ip_transport::TransportError;
use js::{Bench, fitting, pattern, writes};

const TERMINATOR: [u8; 4] = [0xff, 0xd9, 0xff, 0xd9];

fn close(bench: &Bench, session: Box<dyn PanelSession>) {
    let context = bench.context();
    let budget = ExitBudget::new(context.clock, context.exit_budget);
    session.close(&budget).unwrap();
}

/// The writes of one picture whose write number `at` fails with `error`, and of
/// everything asked after it.
fn fail(at: usize, error: TransportError) -> (PanelError, Vec<Vec<u8>>) {
    let bench = Bench::new(JpegSerialModel::ChillArc360);
    let mut session = bench.open();
    let before = writes(&bench.port).len();
    let frame = fitting(session.as_ref(), 9);
    bench.port.fail_write(at, error);
    let failed = session.send(&frame, bench.context()).unwrap_err();
    assert_eq!(session.send(&frame, bench.context()), Err(failed.clone()));
    assert_eq!(session.idle(bench.context()), Err(failed.clone()));
    let light = session.set_brightness(10, bench.context());
    assert_eq!(light, Err(failed.clone()));
    close(&bench, session);
    (failed, writes(&bench.port).split_off(before))
}

#[test]
fn an_envelope_cut_short_ends_the_session_without_a_word_more() {
    let (failed, after) = fail(1, TransportError::Timeout { transferred: 10 });
    // What was left of the envelope and of the end mark.
    assert_eq!(failed, PanelError::Unfinished(1006 + 4 - 10));
    assert_eq!(after.len(), 2);
}

#[test]
fn a_lost_end_mark_is_a_message_cut_too() {
    let (failed, after) = fail(2, TransportError::Timeout { transferred: 0 });
    assert_eq!(failed, PanelError::Unfinished(4));
    assert_eq!(after.len(), 3);
}

#[test]
fn an_unplugged_port_is_reported_as_it_is() {
    let (failed, after) = fail(0, TransportError::Disconnected);
    assert_eq!(failed, PanelError::Transport(TransportError::Disconnected));
    assert_eq!(after.len(), 1);
}

#[test]
fn a_stop_lets_the_picture_under_way_finish() {
    let bench = Bench::new(JpegSerialModel::ChillArc360);
    let mut session = bench.open();
    let before = writes(&bench.port).len();
    bench.stop.stop();
    let frame = fitting(session.as_ref(), 9);
    session.send(&frame, bench.context()).unwrap();
    let envelope = jl_envelope(&pattern(1000)).unwrap();
    let wanted = [jl_command(0x11, &[]), envelope, TERMINATOR.to_vec()];
    assert_eq!(writes(&bench.port)[before..], wanted);
}

#[test]
fn the_brightness_dims_the_pixels_of_both_and_is_said_to_the_jl() {
    for model in [JpegSerialModel::Ds916, JpegSerialModel::ChillArc360] {
        let bench = Bench::new(model);
        let mut session = bench.open();
        session.set_brightness(50, bench.context()).unwrap();
        let said = writes(&bench.port).contains(&jl_command(3, &[50]));
        assert_eq!(said, model == JpegSerialModel::ChillArc360);
        let frame = fitting(session.as_ref(), 200);
        session.send(&frame, bench.context()).unwrap();
        let shape = bench.encoder.shapes.lock().unwrap()[0];
        assert_eq!(shape.2, [100, 100, 100], "dimmed pixels");
    }
}

/// Sends one picture whose JPEG is `size` bytes plus `per_point` for each point
/// of quality.
fn encode(
    model: JpegSerialModel,
    size: usize,
    per_point: usize,
) -> (Bench, Result<(), PanelError>) {
    let bench = Bench::new(model);
    let mut session = bench.open();
    bench.encoder.sized(size);
    bench
        .encoder
        .per_point
        .store(per_point, std::sync::atomic::Ordering::Relaxed);
    session.set_jpeg_quality(80);
    let frame = fitting(session.as_ref(), 9);
    let sent = session.send(&frame, bench.context());
    (bench, sent)
}

#[test]
fn the_quality_drops_by_fifteen_until_the_picture_fits() {
    let (bench, sent) = encode(JpegSerialModel::ChillArc360, 0, 2000);
    assert_eq!(sent, Ok(()));
    // 80, 65, 50 are over 81920 bytes; 35 gives 70000.
    assert_eq!(bench.encoder.qualities(), [80, 65, 50, 35]);
}

#[test]
fn a_picture_that_never_fits_is_not_sent() {
    for (model, limit) in [
        (JpegSerialModel::ChillArc360, 81_920),
        (JpegSerialModel::Ds916, 262_144),
    ] {
        let (bench, sent) = encode(model, limit + 1, 0);
        let too_large = JpegError::TooLarge {
            max_bytes: limit,
            size: limit + 1,
            quality: 10,
        };
        assert_eq!(sent, Err(PanelError::Jpeg(too_large)));
        // The C# stops at 30 and sends it whatever its size (§3.11).
        assert_eq!(bench.encoder.qualities(), [80, 65, 50, 35, 30, 15, 10]);
        assert!(writes(&bench.port).iter().all(|write| write.len() < 100));
    }
}

#[test]
fn a_stop_during_the_opening_is_answered_and_the_jl_told_to_close() {
    // At 500 ms the question has left and the panel says nothing: there is a
    // handshake to undo.
    for (millis, closes) in [(100, false), (500, true)] {
        let bench = Bench::new(JpegSerialModel::ChillArc360);
        let at = Duration::from_millis(millis);
        bench.clock.stop_at(at, &bench.stop);
        assert_eq!(bench.open_at(100).err(), Some(PanelError::Stopped));
        let said = writes(&bench.port).contains(&jl_command(0x21, &[]));
        assert_eq!(said, closes, "{millis}");
    }
}

#[test]
fn a_stop_while_waiting_for_a_silent_ds916_ends_the_opening() {
    let bench = Bench::new(JpegSerialModel::Ds916);
    let at = Duration::from_millis(2500);
    bench.clock.stop_at(at, &bench.stop);
    assert_eq!(bench.open_at(100).err(), Some(PanelError::Stopped));
    assert_eq!(writes(&bench.port).len(), 1);
}
