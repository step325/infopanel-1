//! What is particular to the LY family: acknowledgements, the limit of its
//! JPEG, the flicker fix, the Linux write and cut transfers. The nearest,
//! `thermalright_cut.rs` and `thermalright_pictures.rs`, set up HID and ChiZhu,
//! which have neither acknowledgement nor crop.
#![cfg(feature = "thermalright")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod tr;

use ip_frame::{JpegError, Rotation};
use ip_panels::{PanelDriver, PanelError, PanelSession, PanelSettings};
use ip_transport::{Operation, TransportError};
use tr::{Bench, fitting, frame, journal};

const TIMED_OUT: TransportError = TransportError::Timeout { transferred: 0 };

fn send(bench: &Bench, session: &mut dyn PanelSession) -> Result<(), PanelError> {
    let picture = fitting(session, [0; 3]);
    session.send(&picture, bench.context())
}

/// Opens with an answer of which only the wait matters.
fn opened(saved: &str) -> (Bench, Box<dyn PanelSession>) {
    let bench = Bench::bulk(saved);
    bench.panel.push_read(&[3]);
    let session = bench.open().ok().unwrap();
    (bench, session)
}

fn writes(bench: &Bench) -> usize {
    bench.panel.sent().len()
}

#[test]
fn five_missed_acknowledgements_in_a_row_end_the_session() {
    for saved in ["TrofeoVision916", "TrofeoVision916LY1"] {
        let (bench, mut session) = opened(saved);
        bench.encoder.sized(100);
        for _ in 0..4 {
            send(&bench, session.as_mut()).unwrap();
        }
        bench.panel.push_read(&[1]);
        send(&bench, session.as_mut()).unwrap();
        for _ in 0..4 {
            send(&bench, session.as_mut()).unwrap();
        }
        let error = PanelError::Unacknowledged(5);
        assert_eq!(send(&bench, session.as_mut()), Err(error.clone()));
        let sent = writes(&bench);
        assert_eq!(send(&bench, session.as_mut()), Err(error));
        assert_eq!(writes(&bench), sent);
    }
}

#[test]
fn an_unplugged_panel_does_not_wait_five_times() {
    let (bench, mut session) = opened("TrofeoVision916");
    bench.encoder.sized(100);
    bench.panel.push_read_error(TransportError::Disconnected);
    let error = PanelError::Transport(TransportError::Disconnected);
    assert_eq!(send(&bench, session.as_mut()), Err(error));
}

#[test]
fn no_picture_passes_230000_bytes() {
    for saved in ["TrofeoVision916", "TrofeoVision916LY1"] {
        let (bench, mut session) = opened(saved);
        assert_eq!(session.description().max_frame_bytes, Some(230_000));
        session.set_jpeg_quality(90);
        bench
            .encoder
            .per_point
            .store(3000, std::sync::atomic::Ordering::Relaxed);
        send(&bench, session.as_mut()).unwrap();
        assert_eq!(bench.encoder.qualities(), [90, 85, 80, 75]);

        bench.encoder.sized(240_000);
        let sent = writes(&bench);
        let error = send(&bench, session.as_mut()).err().unwrap();
        assert!(matches!(
            error,
            PanelError::Jpeg(JpegError::TooLarge { .. })
        ));
        assert_eq!(writes(&bench), sent);
    }
}

#[test]
fn the_flicker_fix_drops_the_rows_under_462() {
    let cases = [
        ("TrofeoVision916", true, 462),
        ("TrofeoVision916V2", true, 462),
        ("TrofeoVision916", false, 480),
        ("TrofeoVision113", true, 400),
        ("TrofeoVision916LY1", true, 480),
    ];
    for (saved, flicker_fix, rows) in cases {
        let mut bench = Bench::bulk(saved);
        bench.flicker_fix = flicker_fix;
        bench.panel.push_read(&[3]);
        let mut session = bench.open().ok().unwrap();
        // The renderer still draws the whole height.
        let plan = session.frame_plan(Rotation::None);
        let picture = frame(plan.width, plan.height, [9, 9, 9]);
        let mut data = picture.as_ref().clone();
        let stride = data.stride();
        if let Some(below) = data.data_mut().get_mut(stride * 462..) {
            below.fill(255);
        }
        session.send(&data, bench.context()).unwrap();
        let (width, height, last) = bench.encoder.shapes.lock().unwrap()[0];
        assert_eq!((width, height), (plan.width, rows), "{saved}");
        // Rows from 462 down are white.
        let kept = if rows <= 462 { 9 } else { 255 };
        assert_eq!(last, [kept; 3], "{saved}");
    }
}

#[test]
fn the_linux_port_writes_an_ly_picture_in_one_transfer() {
    for (saved, size, deadline) in [
        ("TrofeoVision916", 12_288, 2000),
        ("TrofeoVision916LY1", 10_752, 1000),
    ] {
        let bench = Bench::bulk(saved);
        bench.panel.push_read(&[3]);
        let mut driver = bench.driver().writing_whole();
        let settings = PanelSettings::default();
        let mut session = driver.open(settings, bench.context()).ok().unwrap();
        bench.encoder.sized(10_000);
        let before = journal(&bench.panel).len();
        send(&bench, session.as_mut()).unwrap();
        let after = journal(&bench.panel);
        let write = format!("{deadline} {size} ");
        assert!(after[before].contains(&write), "{}", after[before]);
        assert!(after[before + 1].starts_with("R 81 500"));
    }
}

#[test]
fn a_write_that_fails_inside_a_picture_ends_the_writing_on_that_connection() {
    let (bench, mut session) = opened("TrofeoVision916");
    bench.encoder.sized(10_000);
    // Three transfers of 4096; the second fails.
    bench.panel.fail_write(1, TIMED_OUT);
    let error = send(&bench, session.as_mut()).err().unwrap();
    assert_eq!(error, PanelError::Unfinished(8192));
    let sent = writes(&bench);
    assert_eq!(send(&bench, session.as_mut()), Err(error));
    session.close(&bench.context().farewell()).unwrap();
    assert_eq!(writes(&bench), sent);
    // No acknowledgement is waited for.
    let reads = bench.panel.operations().into_iter();
    let reads = reads.filter(|o| matches!(o, Operation::BulkRead { .. }));
    assert_eq!(reads.count(), 0);
}

#[test]
fn a_failed_init_write_opens_nothing() {
    for saved in ["TrofeoVision916", "TrofeoVision916LY1"] {
        let bench = Bench::bulk(saved);
        bench.panel.fail_write(0, TIMED_OUT);
        let error = PanelError::Transport(TIMED_OUT);
        assert_eq!(bench.open().err(), Some(error));
        let part = TransportError::Timeout { transferred: 96 };
        let bench = Bench::bulk(saved);
        bench.panel.fail_write(0, part);
        let error = bench.open().err().unwrap();
        assert!(matches!(error, PanelError::Unfinished(_)), "{error:?}");
        assert_eq!(writes(&bench), 1);
    }
}
