//! The frames of one open panel.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::time::Duration;

use ip_frame::{Frame, Rotation};

use super::PanelJob;
use super::backoff::Backoff;
use crate::{
    FpsCounter, FramePlan, PanelError, PanelEvent, PanelFeed, PanelSession, RepeatPolicy,
    RunContext,
};

/// What the panel has been told so far.
struct Shown {
    brightness: u8,
    rotation: Rotation,
    /// Version of the frame on the panel.
    version: Option<u64>,
}

/// Sends frames until the stop is raised or something fails.
pub(super) fn stream(
    job: &mut PanelJob<'_>,
    session: &mut dyn PanelSession,
    brightness: u8,
    context: RunContext<'_>,
    backoff: &mut Backoff<'_>,
) -> Result<(), PanelError> {
    let max_fps = session.description().max_fps;
    let mut counter = FpsCounter::new(max_fps, context.clock.now());
    let mut shown = Shown {
        brightness,
        rotation: Rotation::None,
        version: None,
    };
    while !context.stop.is_stopped() {
        let started = context.clock.now();
        let settings = job.feed.settings();
        shown.apply(session, settings.brightness.min(100), settings.rotation)?;
        let plan = session.frame_plan(settings.rotation);
        if let Some(frame) = draw(job.feed, &plan)?
            && shown.is_due(session, &frame)
        {
            let leaving = context.clock.now();
            session.send(&frame)?;
            shown.version = Some(frame.version());
            backoff.reset();
            let now = context.clock.now();
            counter.record(now, now.saturating_sub(leaving));
            job.observer.event(PanelEvent::Sent {
                fps: counter.frames_per_second(),
                frame_time: counter.frame_time(),
            });
        }
        let fps = settings.target_fps.min(max_fps);
        let period = session
            .description()
            .cadence
            .period(fps, counter.frame_time());
        let spent = context.clock.now().saturating_sub(started);
        let rest = period.saturating_sub(spent);
        if rest > Duration::ZERO && !context.wait(rest) {
            break;
        }
    }
    Ok(())
}

impl Shown {
    /// Passes the changes of the live settings on; either makes the next frame
    /// due even if its content is the same.
    fn apply(
        &mut self,
        session: &mut dyn PanelSession,
        brightness: u8,
        rotation: Rotation,
    ) -> Result<(), PanelError> {
        if brightness != self.brightness {
            session.set_brightness(brightness)?;
            self.brightness = brightness;
            self.version = None;
        }
        if rotation != self.rotation {
            self.rotation = rotation;
            self.version = None;
        }
        Ok(())
    }

    fn is_due(&self, session: &dyn PanelSession, frame: &Frame) -> bool {
        let repeat = session.description().repeat;
        repeat == RepeatPolicy::Resend || self.version != Some(frame.version())
    }
}

/// Asks for the picture. A renderer that panics is a renderer that failed: the
/// panel must still get its exit sequence and be restarted.
fn draw(feed: &mut dyn PanelFeed, plan: &FramePlan) -> Result<Option<Arc<Frame>>, PanelError> {
    catch_unwind(AssertUnwindSafe(|| feed.frame(plan)))
        .map_err(|_| PanelError::Draw("the renderer panicked".to_owned()))?
        .map_err(PanelError::Draw)
}
