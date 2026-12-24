//! The interrupted transfers seen from `run_panel`: the picture under way at a
//! stop leaves whole, and a cut one is told and followed by a fresh opening.
//! The nearest, `serial_cut_lifecycle.rs`, does the second for the serial ports.
#![cfg(feature = "thermalright")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod blank;
mod tr;

use std::sync::Arc;
use std::time::Duration;

use blank::run_without_profile;
use ip_frame::Frame;
use ip_panels::{
    FramePlan, PanelDriver, PanelEvent, PanelFeed, PanelJob, PanelObserver, PanelSettings,
    run_panel,
};
use ip_transport::{Clock, StopSignal, TransportError};
use tr::{Bench, SlowOpener, frame, trofeo_reply};

/// The same black picture, and a stop after `left` of them.
struct Still {
    left: u32,
    stop: StopSignal,
    picture: Option<Arc<Frame>>,
}

impl PanelFeed for Still {
    fn settings(&mut self) -> PanelSettings {
        PanelSettings::default()
    }

    fn frame(&mut self, plan: &FramePlan) -> Result<Option<Arc<Frame>>, String> {
        let Some(left) = self.left.checked_sub(1) else {
            self.stop.stop();
            return Ok(None);
        };
        self.left = left;
        let picture = || frame(plan.width, plan.height, [0; 3]);
        Ok(Some(self.picture.get_or_insert_with(picture).clone()))
    }
}

#[derive(Default)]
struct Told(Vec<String>);

impl PanelObserver for Told {
    fn event(&mut self, event: PanelEvent<'_>) {
        self.0.push(match event {
            PanelEvent::Opened(description) => format!("opened {}", description.model),
            PanelEvent::Sent { .. } => "sent".to_owned(),
            PanelEvent::Failed(error) => format!("failed {error}"),
            PanelEvent::Dropped(error) => format!("dropped {error}"),
            PanelEvent::Closed => "closed".to_owned(),
        });
    }
}

fn run(bench: &Bench, per_write: Duration, pictures: u32) -> Vec<String> {
    let mut links = bench.links();
    links.opener = Box::new(SlowOpener {
        inner: bench.opener.clone(),
        clock: bench.clock.clone(),
        per_write,
    });
    let mut driver = bench.driver_with(links);
    let mut feed = Still {
        left: pictures,
        stop: bench.stop.clone(),
        picture: None,
    };
    let mut told = Told::default();
    let job = PanelJob {
        driver: &mut driver,
        feed: &mut feed,
        observer: &mut told,
    };
    run_panel(job, bench.context());
    told.0
}

/// A Trofeo Vision that answers, its pictures of 4000 bytes being 8 reports.
fn bench() -> Bench {
    let bench = Bench::trofeo("TrofeoVision");
    bench.encoder.sized(4000);
    bench.panel.push_read(&trofeo_reply(0x80));
    bench
}

#[test]
fn a_stop_during_a_picture_lets_it_leave_whole_and_nothing_follows() {
    let bench = bench();
    // The opening takes 450 ms; each report then takes 100.
    let during = bench.clock.now() + Duration::from_millis(1000);
    bench.clock.stop_at(during, &bench.stop);
    let told = run(&bench, Duration::from_millis(100), 9);
    assert_eq!(bench.panel.sent().len(), 1 + 8);
    assert_eq!(told, ["opened Trofeo Vision 6.86\"", "sent", "closed"]);
}

#[test]
fn a_cut_picture_is_told_and_the_next_opening_starts_from_the_init() {
    let bench = bench();
    bench.panel.push_read(&trofeo_reply(0x80));
    // The init, two reports, then nothing moves.
    let timed_out = TransportError::Timeout { transferred: 0 };
    bench.panel.fail_write(3, timed_out);
    let told = run(&bench, Duration::ZERO, 2);
    let cut = "failed message cut short, 3072 bytes still expected by the panel";
    let opened = "opened Trofeo Vision 6.86\"";
    // The second "sent" is the black of the turn that raises the stop.
    assert_eq!(
        told,
        [opened, "closed", cut, opened, "sent", "sent", "closed"]
    );
    let sent = bench.panel.sent();
    // The init and two reports, then the init again and two whole pictures.
    assert_eq!(sent.len(), 4 + 1 + 2 * 8);
    assert_eq!(sent[4], sent[0]);
}

// `TDT:228-229` and `:264-265`: with no profile a black picture leaves at every
// period.
#[test]
fn with_no_profile_a_black_picture_leaves_at_every_period() {
    let bench = bench();
    bench.encoder.sized(10);
    run_without_profile(&mut bench.driver(), bench.context(), 3);
    // The init, then one report for each black picture, encoded once.
    assert_eq!(bench.panel.sent().len(), 1 + 3);
    assert_eq!(*bench.encoder.shapes.lock().unwrap(), [(1280, 480, [0; 3])]);
}

/// The millisecond of each failure told.
struct Failures {
    clock: ip_transport::FakeClock,
    at: Vec<u128>,
}

impl PanelObserver for Failures {
    fn event(&mut self, event: PanelEvent<'_>) {
        if matches!(event, PanelEvent::Failed(_)) {
            self.at.push(self.clock.now().as_millis());
        }
    }
}

// `OPEN_FAILURE_BACKOFF_MS`, ten seconds (`TDT:47-48`), then the second and the
// 300 ms of the supervisor.
#[test]
fn a_panel_that_cannot_be_reached_is_not_looked_for_every_second() {
    let bench = Bench::chizhu(None);
    bench.enumerator.set_devices(Vec::new());
    bench.clock.stop_at(Duration::from_secs(25), &bench.stop);
    let mut driver = bench.driver();
    let mut feed = Still {
        left: 0,
        stop: bench.stop.clone(),
        picture: None,
    };
    let mut told = Failures {
        clock: bench.clock.clone(),
        at: Vec::new(),
    };
    let job = PanelJob {
        driver: &mut driver,
        feed: &mut feed,
        observer: &mut told,
    };
    run_panel(job, bench.context());
    assert_eq!(told.at, [300, 11_600, 22_900]);
}

#[test]
fn only_a_panel_not_reached_waits_long() {
    let wait_after = |bench: Bench| {
        let mut driver = bench.driver();
        let opened = driver.open(PanelSettings::default(), bench.context());
        (opened.is_ok(), driver.retry_delay())
    };
    let long = Some(Duration::from_millis(11_300));

    let absent = Bench::trofeo("TrofeoVision");
    absent.enumerator.set_devices(Vec::new());
    assert_eq!(wait_after(absent), (false, long));
    let denied = Bench::trofeo("TrofeoVision");
    denied.opener.fail_next(TransportError::AccessDenied);
    assert_eq!(wait_after(denied), (false, long));
    // The init of a disk that fails, after five polls with no answer.
    let disk = Bench::scsi();
    disk.panel.fail_write(0, TransportError::AccessDenied);
    assert_eq!(wait_after(disk), (false, long));
    // The panel is there and did not answer as wanted.
    assert_eq!(wait_after(Bench::chizhu(None)), (false, None));
    assert_eq!(wait_after(Bench::trofeo("TrofeoVision")), (false, None));
    let answering = Bench::trofeo("TrofeoVision");
    answering.panel.push_read(&trofeo_reply(0x80));
    assert_eq!(wait_after(answering), (true, None));
}
