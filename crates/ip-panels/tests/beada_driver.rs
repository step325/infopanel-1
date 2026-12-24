//! The open panel: refusals, failures and the exit sequence. Deduced from
//! `BeadaPanelDeviceTask.cs`; the bytes are compared in `beada_sessions.rs`.
#![cfg(feature = "beada")]
#![allow(clippy::unwrap_used, reason = "helpers of the tests")]

mod panel;

use std::time::Duration;

use ip_frame::{AlphaType, Frame, FrameError, PixelFormat, Rotation};
use ip_panels::{
    ExitBudget, LifecyclePolicy, PanelDriver, PanelError, PanelSession, PanelSettings, RepeatPolicy,
};
use ip_transport::{Operation, TransportError, TransportKind};
use panel::{Bench, model_6, queue_query, solid, writes};

const TIMED_OUT: TransportError = TransportError::Timeout { transferred: 0 };

fn opened(bench: &Bench) -> Box<dyn PanelSession> {
    bench.open(&model_6()).ok().unwrap()
}

fn budget(bench: &Bench) -> ExitBudget<'_> {
    bench.context().farewell()
}

#[test]
fn the_description_tells_what_the_renderer_must_produce() {
    let bench = Bench::new();
    let session = opened(&bench);
    let description = session.description();
    assert_eq!(description.model, "6");
    assert_eq!(description.repeat, RepeatPolicy::Resend);
    assert_eq!(description.max_fps, 60);
    let plan = session.frame_plan(Rotation::Deg90);
    assert_eq!((plan.width, plan.height), (480, 1280));
    assert_eq!(plan.format, PixelFormat::Rgb565Le);
    assert_eq!(plan.alpha, AlphaType::Opaque);
    assert_eq!(plan.rotation, Rotation::Deg90);
}

#[test]
fn a_frame_of_another_size_or_format_is_not_sent() {
    let bench = Bench::new();
    let mut session = opened(&bench);
    let before = writes(&bench.panel).len();
    let small = solid(480, 1279, [0, 0]);
    let refused = session.send(&small, bench.context());
    assert!(matches!(
        refused,
        Err(PanelError::Frame(FrameError::Size { .. }))
    ));
    let swapped = Frame::black(480, 1280, PixelFormat::Rgb565Be).unwrap();
    assert_eq!(
        session.send(&swapped, bench.context()),
        Err(PanelError::Format)
    );
    assert_eq!(writes(&bench.panel).len(), before);
}

#[test]
fn a_reply_that_cannot_be_read_ends_the_opening_and_closes_the_device() {
    let bench = Bench::new();
    queue_query(&bench.panel, &model_6());
    queue_query(&bench.panel, &[0; 100]);
    let refused = bench
        .driver()
        .open(PanelSettings::default(), bench.context())
        .err();
    assert!(
        matches!(refused, Some(PanelError::Handshake(_))),
        "{refused:?}"
    );
    let last = bench.panel.operations().pop().unwrap();
    assert_eq!(last, Operation::Closed(TransportKind::Bulk));
    assert_eq!(writes(&bench.panel).len(), 2, "nothing but the two queries");
}

#[test]
fn a_frame_that_does_not_leave_is_an_error() {
    let bench = Bench::new();
    let mut session = opened(&bench);
    bench.panel.fail_write(0, TIMED_OUT);
    let failed = session.send(&solid(480, 1280, [1, 2]), bench.context());
    assert_eq!(failed, Err(PanelError::Transport(TIMED_OUT)));
}

#[test]
fn a_hung_panel_cannot_stretch_the_exit_sequence_past_its_budget() {
    let bench = Bench::new();
    let session = opened(&bench);
    for _ in 0..3 {
        bench.panel.fail_write(0, TIMED_OUT);
    }
    let before = writes(&bench.panel).len();
    let started = ip_transport::Clock::now(&bench.clock);
    let closed = session.close(&budget(&bench));
    assert_eq!(closed, Err(PanelError::Transport(TIMED_OUT)));
    let spent = ip_transport::Clock::now(&bench.clock) - started;
    assert_eq!(spent, Duration::from_millis(3000));
    let exit = &writes(&bench.panel)[before..];
    assert_eq!(exit.len(), 2, "no time left for the end tag");
    assert!(exit[0].starts_with("W 02 2000 "));
    assert!(exit[1].starts_with("W 01 1000 frame 1228800 0000"));
}

// Writes that succeed slowly spend the budget as well as those that hang: a
// step left out is a failure of the exit sequence, never a silent success.
#[test]
fn an_exit_sequence_cut_by_its_budget_says_so() {
    let bench = Bench::new();
    let session = opened(&bench);
    let before = writes(&bench.panel).len();
    let mut context = bench.context();
    context.exit_budget = Duration::ZERO;
    let closed = session.close(&context.farewell());
    assert_eq!(closed, Err(PanelError::Transport(TIMED_OUT)));
    assert_eq!(writes(&bench.panel).len(), before);
}

#[test]
fn an_unplugged_panel_is_not_sent_the_rest_of_the_exit_sequence() {
    let bench = Bench::new();
    let session = opened(&bench);
    bench.panel.disconnect();
    let before = writes(&bench.panel).len();
    let closed = session.close(&budget(&bench));
    assert_eq!(
        closed,
        Err(PanelError::Transport(TransportError::Disconnected))
    );
    assert_eq!(writes(&bench.panel).len(), before + 1);
}

// The C# ignores the outcome of the reset, the light and the start tag.
#[test]
fn a_refused_reset_does_not_stop_the_opening() {
    let bench = Bench::new();
    bench.panel.fail_write(2, TIMED_OUT);
    let mut session = opened(&bench);
    assert!(
        session
            .send(&solid(480, 1280, [1, 2]), bench.context())
            .is_ok()
    );
}

#[test]
fn only_the_beada_identifiers_are_recognized() {
    let bench = Bench::new();
    let driver = bench.driver();
    assert_eq!(driver.lifecycle_policy(), LifecyclePolicy::supervised());
    assert!(driver.recognizes(&panel::listed("p", "id")));
    let mut other = panel::listed("p", "id");
    other.usb_id = Some(ip_transport::UsbId::new(0x4e58, 0x1002));
    assert!(!driver.recognizes(&other));
    other.usb_id = None;
    assert!(!driver.recognizes(&other));
}

/// The page shows the firmware of an open panel (`UsbPanelsPage.xaml:118-123`).
#[test]
fn what_the_panel_said_of_itself_is_left_for_the_application() {
    let bench = Bench::new();
    let mut driver = bench.driver();
    let identity = driver.identity();
    assert_eq!(identity.get(), None);
    panel::queue_query(&bench.panel, &model_6());
    panel::queue_query(&bench.panel, &model_6());
    let settings = PanelSettings::default();
    let session = driver.open(settings, bench.context()).ok().unwrap();
    let said = identity.get().unwrap();
    assert_eq!((said.model.name, said.firmware_version), ("6", 770));
    drop(session);
}
