//! Refusals, failures, deadlines and stop of the serial driver. Deduced from
//! `TuringPanelSerialTask.cs` and from the corrections to it; the bytes are
//! compared in `serial_sessions.rs`.
#![cfg(feature = "turing-serial")]
#![allow(clippy::unwrap_used, reason = "helpers of the tests")]

mod fakes;
mod serial_bench;

use std::time::Duration;

use fakes::{Journal, ScriptFeed, Step};
use ip_frame::{AlphaType, Frame, FrameError, PixelFormat, Rotation};
use ip_panels::turing_serial::TuringSerialModel;
use ip_panels::{
    LifecyclePolicy, PanelDriver, PanelError, PanelJob, PanelSettings, RepeatPolicy, RunContext,
    run_panel,
};
use ip_transport::Clock;
use serial_bench::{Bench, TIMED_OUT, black, greeting, writes};

const C: TuringSerialModel = TuringSerialModel::Rev5Inch;
const A: TuringSerialModel = TuringSerialModel::Turing35;

#[test]
fn the_description_tells_what_the_renderer_must_produce() {
    let sizes = [(320, 480), (800, 480), (480, 1920), (480, 480)];
    for (model, size) in TuringSerialModel::ALL.into_iter().zip(sizes) {
        let session = Bench::new(model).open();
        let description = session.description();
        assert_eq!(description.model, model.name());
        assert_eq!(description.repeat, RepeatPolicy::Skip);
        assert_eq!(description.cadence.send_time_percent, 0);
        // No orientation command is sent: the renderer turns the picture.
        let plan = session.frame_plan(Rotation::Deg90);
        assert_eq!(
            (plan.width, plan.height, plan.rotation),
            (size.0, size.1, Rotation::Deg90)
        );
        assert_eq!(plan.format, PixelFormat::Bgra8888);
        assert_eq!(plan.alpha, AlphaType::Premultiplied);
    }
}

#[test]
fn a_frame_of_another_size_or_format_is_not_sent() {
    let bench = Bench::new(C);
    let mut session = bench.open();
    let before = writes(&bench.port).len();
    let small = session.send(&black(800, 479), bench.context());
    assert!(matches!(
        small,
        Err(PanelError::Frame(FrameError::Size { .. }))
    ));
    let opaque = Frame::black(800, 480, PixelFormat::Bgra8888).unwrap();
    assert_eq!(
        session.send(&opaque, bench.context()),
        Err(PanelError::Format)
    );
    assert_eq!(writes(&bench.port).len(), before);
}

// The C# gives no deadline to the writes of revision A.
#[test]
fn a_hung_port_ends_the_send_and_cannot_stretch_the_exit_sequence() {
    let bench = Bench::new(A);
    let mut session = bench.open();
    // The header of the picture: the panel is left waiting for nothing.
    bench.port.fail_write(0, TIMED_OUT);
    let failed = session.send(&black(320, 480), bench.context());
    assert_eq!(failed, Err(PanelError::Transport(TIMED_OUT)));
    bench.port.fail_write(0, TIMED_OUT);
    let started = bench.clock.now();
    let closed = session.close(&bench.context().farewell());
    assert_eq!(closed, Err(PanelError::Transport(TIMED_OUT)));
    assert_eq!(bench.clock.now() - started, Duration::from_millis(1000));
}

#[test]
fn no_message_starts_once_the_exit_budget_of_a_stop_is_spent() {
    let bench = Bench::new(C);
    let mut session = bench.open();
    bench.stop.stop();
    let mut context = RunContext::new(&bench.clock, &bench.stop);
    context.exit_budget = Duration::ZERO;
    let before = writes(&bench.port).len();
    assert_eq!(
        session.send(&black(800, 480), context),
        Err(PanelError::Stopped)
    );
    assert_eq!(writes(&bench.port).len(), before);
}

#[test]
fn a_stop_before_the_screen_is_on_opens_nothing() {
    let bench = Bench::new(C);
    bench.greet(greeting(C));
    bench.stop.stop();
    let refused = bench
        .driver()
        .open(PanelSettings::default(), bench.context())
        .err();
    assert_eq!(refused, Some(PanelError::Stopped));
    assert_eq!(writes(&bench.port).len(), 0);
}

// The restart: the C# ends the task and its supervisor starts another. The new
// session cannot rely on what is on screen, so it sends the whole picture.
#[test]
fn after_a_failed_write_the_panel_is_opened_again_and_fed_whole() {
    let bench = Bench::new(A);
    // The third write is the header of the first picture.
    bench.port.fail_write(2, TIMED_OUT);
    let journal = Journal::on(bench.clock.clone());
    let mut driver = bench.driver();
    let frame = black(320, 480);
    let steps = vec![Step::Show(frame.clone()), Step::Show(frame)];
    let mut feed = ScriptFeed::new(journal.clone(), bench.stop.clone(), steps);
    let mut observer = journal.clone();
    let job = PanelJob {
        driver: &mut driver,
        feed: &mut feed,
        observer: &mut observer,
    };
    run_panel(job, &LifecyclePolicy::default(), bench.context());
    assert!(journal.lines().iter().any(|line| line.contains("failed")));
    let sent = writes(&bench.port);
    let commands: Vec<u8> = sent.iter().filter(|w| w.len() == 6).map(|w| w[5]).collect();
    // On, light, picture (failed), off; on, light, picture, off.
    assert_eq!(commands, [109, 110, 197, 108, 109, 110, 197, 108]);
    let pixels: usize = sent.iter().filter(|w| w.len() > 6).map(Vec::len).sum();
    assert_eq!(pixels, 320 * 480 * 2);
}

// The C# gives each byte a second and reads up to 1024 of them.
#[test]
fn an_answer_that_trickles_cannot_hold_the_driver() {
    let bench = Bench::new(C);
    let mut session = bench.open_slow(greeting(C));
    for _ in 0..100 {
        bench.port.push_read(b"n");
    }
    let started = bench.clock.now();
    session.send(&black(800, 480), bench.context()).unwrap();
    // Two answers, two seconds each.
    assert_eq!(bench.clock.now() - started, Duration::from_secs(4));
}

#[test]
fn a_greeting_that_trickles_is_given_up() {
    let bench = Bench::new(C);
    for _ in 0..100 {
        bench.port.push_read(b"c");
    }
    let driver = bench.slow_driver();
    let refused = bench.open_with(driver).err();
    assert!(
        matches!(refused, Some(PanelError::Handshake(_))),
        "{refused:?}"
    );
    assert_eq!(bench.clock.now(), Duration::from_secs(3));
}
