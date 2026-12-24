//! A panel cut short in the loop of `run_panel`: whoever shows its state is told
//! to have it plugged in again, and it is opened again after the usual wait. The
//! nearest, `recovery.rs`, scripts the errors of a fake driver; here the error
//! is that of the serial one.
#![cfg(feature = "turing-serial")]
#![allow(clippy::unwrap_used, reason = "helpers of the tests")]

mod serial_bench;

use std::sync::Arc;
use std::time::Duration;

use ip_frame::Frame;
use ip_panels::turing_serial::TuringSerialModel;
use ip_panels::{
    FramePlan, PanelDriver, PanelError, PanelEvent, PanelFeed, PanelJob, PanelObserver,
    PanelSettings, run_panel,
};
use ip_transport::{Clock, FakeClock, StopSignal};
use serial_bench::{Bench, TIMED_OUT, black};

struct Still(Arc<Frame>);

impl PanelFeed for Still {
    fn settings(&mut self) -> PanelSettings {
        PanelSettings::default()
    }

    fn frame(&mut self, _plan: &FramePlan) -> Result<Option<Arc<Frame>>, String> {
        Ok(Some(self.0.clone()))
    }
}

/// Keeps the failures and the openings with their times; stops at the second
/// opening.
struct Watch {
    clock: FakeClock,
    stop: StopSignal,
    failures: Vec<(Duration, PanelError)>,
    openings: Vec<Duration>,
}

impl PanelObserver for Watch {
    fn event(&mut self, event: PanelEvent<'_>) {
        match event {
            PanelEvent::Failed(error) => self.failures.push((self.clock.now(), error.clone())),
            PanelEvent::Opened(_) => {
                self.openings.push(self.clock.now());
                if self.openings.len() == 2 {
                    self.stop.stop();
                }
            }
            _ => {}
        }
    }
}

#[test]
fn a_cut_is_reported_and_the_panel_opened_again_after_a_wait() {
    let bench = Bench::new(TuringSerialModel::Turing35);
    // Screen on, brightness, header and one piece of the picture.
    bench.port.fail_write(4, TIMED_OUT);
    let mut driver = bench.driver();
    let mut feed = Still(black(320, 480));
    let mut watch = Watch {
        clock: bench.clock.clone(),
        stop: bench.stop.clone(),
        failures: Vec::new(),
        openings: Vec::new(),
    };
    let job = PanelJob {
        driver: &mut driver as &mut dyn PanelDriver,
        feed: &mut feed,
        observer: &mut watch,
    };
    run_panel(job, bench.context());
    let left = 320 * 480 * 2 - 4096;
    let (failed_at, error) = watch.failures[0].clone();
    assert_eq!(error, PanelError::Unfinished(left));
    assert_eq!(watch.failures.len(), 1);
    assert!(watch.openings[1] - failed_at >= Duration::from_millis(1300));
}
