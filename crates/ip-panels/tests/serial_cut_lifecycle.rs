//! A panel cut short in the loop of `run_panel`: whoever shows its state is told
//! to have it plugged in again, it is not told to switch off, and the same driver
//! opens it again after the usual wait. The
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
use ip_transport::{Clock, FakeClock, FakeDevice, StopSignal};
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
    port: FakeDevice,
    /// What had been written by the last opening.
    written: Vec<Vec<u8>>,
}

impl PanelObserver for Watch {
    fn event(&mut self, event: PanelEvent<'_>) {
        match event {
            PanelEvent::Failed(error) => self.failures.push((self.clock.now(), error.clone())),
            PanelEvent::Opened(_) => {
                self.openings.push(self.clock.now());
                self.written = self.port.sent();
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
        port: bench.port.clone(),
        written: Vec::new(),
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
    // Screen on and full light, around the header, the piece that got through
    // and the one that failed: no screen off, then the same two again.
    let usual = [[0, 0, 0, 0, 0, 109], [0, 0, 0, 0, 0, 110]];
    let written = watch.written;
    assert_eq!(written.len(), 7);
    assert_eq!(written[..2], usual);
    assert_eq!((written[2].len(), written[3].len()), (6, 4096));
    assert_eq!(written[5..], usual);
}
