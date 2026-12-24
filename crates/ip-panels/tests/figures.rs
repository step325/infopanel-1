//! The figures of a panel spared unchanged pictures. The C# counts every turn of
//! its serial loop with the whole time of the turn, drawing included, whether it
//! writes or not (`TuringPanelSerialTask.cs:113-173`, deduced from reading). The
//! nearest, `lifecycle.rs::a_panel_that_allows_it_is_spared_an_unchanged_picture`,
//! records the sends and not the figures.

mod fakes;

use std::sync::Arc;
use std::time::Duration;

use fakes::{FakeDriver, Journal, Plan, picture};
use ip_frame::Frame;
use ip_panels::{
    FramePlan, LifecyclePolicy, PanelEvent, PanelFeed, PanelJob, PanelObserver, PanelSettings,
    RepeatPolicy, RunContext, run_panel,
};
use ip_transport::{FakeClock, StopSignal};

const DRAWING: Duration = Duration::from_millis(30);

/// A still picture that takes its time to draw.
struct SlowDrawing {
    clock: FakeClock,
    stop: StopSignal,
    frame: Arc<Frame>,
    turns: usize,
}

impl PanelFeed for SlowDrawing {
    fn settings(&mut self) -> PanelSettings {
        PanelSettings::default()
    }

    fn frame(&mut self, _plan: &FramePlan) -> Result<Option<Arc<Frame>>, String> {
        self.clock.advance(DRAWING);
        if self.turns == 0 {
            self.stop.stop();
            return Ok(None);
        }
        self.turns -= 1;
        Ok(Some(self.frame.clone()))
    }
}

#[derive(Default)]
struct Figures(Vec<(u32, u128)>);

impl PanelObserver for Figures {
    fn event(&mut self, event: PanelEvent<'_>) {
        if let PanelEvent::Sent { fps, frame_time } = event {
            self.0.push((fps, frame_time.as_millis()));
        }
    }
}

fn figures(repeat: RepeatPolicy) -> Vec<(u32, u128)> {
    let journal = Journal::default();
    let stop = StopSignal::new();
    let plan = Plan {
        repeat,
        ..Plan::default()
    };
    let mut driver = FakeDriver::new(journal.clone(), plan);
    let mut feed = SlowDrawing {
        clock: journal.clock.clone(),
        stop: stop.clone(),
        frame: picture(1),
        turns: 30,
    };
    let mut seen = Figures::default();
    let job = PanelJob {
        driver: &mut driver,
        feed: &mut feed,
        observer: &mut seen,
    };
    let context = RunContext::new(&journal.clock, &stop);
    run_panel(job, &LifecyclePolicy::default(), context);
    seen.0
}

#[test]
fn a_still_picture_keeps_the_figures_of_the_loop_running() {
    let seen = figures(RepeatPolicy::Skip);
    // The 30 turns and the one that finds the script over.
    assert_eq!(seen.len(), 31, "{seen:?}");
    assert_eq!(seen.last(), Some(&(15, 30)));
}

#[test]
fn a_panel_fed_again_is_counted_by_its_sends() {
    let seen = figures(RepeatPolicy::Resend);
    assert_eq!(seen.len(), 30);
    assert_eq!(seen.last(), Some(&(15, 0)));
}
