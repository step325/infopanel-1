//! A renderer with no profile, run through `run_panel`.

#![allow(clippy::panic, reason = "a failure of the panel fails the test")]

use std::sync::Arc;

use ip_frame::Frame;
use ip_panels::{
    FramePlan, PanelDriver, PanelEvent, PanelFeed, PanelJob, PanelObserver, PanelSettings,
    RunContext, run_panel,
};
use ip_transport::StopSignal;

/// Nothing to show for `left` turns; the stop is raised in the last one.
struct Nothing {
    left: u32,
    stop: StopSignal,
}

impl PanelFeed for Nothing {
    fn settings(&mut self) -> PanelSettings {
        PanelSettings::default()
    }

    fn frame(&mut self, _plan: &FramePlan) -> Result<Option<Arc<Frame>>, String> {
        self.left = self.left.saturating_sub(1);
        if self.left == 0 {
            self.stop.stop();
        }
        Ok(None)
    }
}

struct Deaf;

impl PanelObserver for Deaf {
    fn event(&mut self, event: PanelEvent<'_>) {
        if let PanelEvent::Failed(error) | PanelEvent::Dropped(error) = event {
            panic!("{error}");
        }
    }
}

/// Runs the panel of `driver` for `turns` turns with no profile.
pub fn run_without_profile(driver: &mut dyn PanelDriver, context: RunContext<'_>, turns: u32) {
    let mut feed = Nothing {
        left: turns,
        stop: context.stop.clone(),
    };
    let job = PanelJob {
        driver,
        feed: &mut feed,
        observer: &mut Deaf,
    };
    run_panel(job, context);
}
