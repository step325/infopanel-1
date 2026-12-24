//! The frames of one open panel.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::time::Duration;

use ip_frame::{Frame, JpegError, Rotation};

use super::PanelJob;
use super::backoff::Backoff;
use crate::{
    FpsCounter, FramePlan, PanelError, PanelEvent, PanelFeed, PanelSession, PanelSettings,
    RepeatPolicy, RunContext,
};

/// What the panel has been told so far.
struct Shown {
    brightness: u8,
    rotation: Rotation,
    jpeg_quality: Option<u8>,
    /// Version of the frame on the panel, or given up.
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
        jpeg_quality: None,
        version: None,
    };
    while !context.stop.is_stopped() {
        let started = context.clock.now();
        let settings = job.feed.settings();
        shown.apply(session, settings, context)?;
        let plan = session.frame_plan(settings.rotation);
        if let Some(frame) = draw(job.feed, &plan)?
            && shown.is_due(session, &frame)
        {
            shown.version = Some(frame.version());
            let leaving = context.clock.now();
            if delivered(job, session.send(&frame, context))? {
                backoff.reset();
                let now = context.clock.now();
                counter.record(now, now.saturating_sub(leaving));
                job.observer.event(PanelEvent::Sent {
                    fps: counter.frames_per_second(),
                    frame_time: counter.frame_time(),
                });
            }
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
    /// Passes the changes of the live settings on; any of them makes the next
    /// frame due even if its content is the same.
    fn apply(
        &mut self,
        session: &mut dyn PanelSession,
        settings: PanelSettings,
        context: RunContext<'_>,
    ) -> Result<(), PanelError> {
        let brightness = settings.brightness.min(100);
        if brightness != self.brightness {
            session.set_brightness(brightness, context)?;
            self.brightness = brightness;
            self.version = None;
        }
        if settings.rotation != self.rotation {
            self.rotation = settings.rotation;
            self.version = None;
        }
        if self.jpeg_quality != Some(settings.jpeg_quality) {
            session.set_jpeg_quality(settings.jpeg_quality);
            self.jpeg_quality = Some(settings.jpeg_quality);
            self.version = None;
        }
        Ok(())
    }

    fn is_due(&self, session: &dyn PanelSession, frame: &Frame) -> bool {
        let repeat = session.description().repeat;
        repeat == RepeatPolicy::Resend
            || session.wants_frame()
            || self.version != Some(frame.version())
    }
}

/// Whether the frame reached the panel. A picture that does not fit its limit is
/// given up without a restart, which would draw the same one again for ever.
fn delivered(job: &mut PanelJob<'_>, sent: Result<(), PanelError>) -> Result<bool, PanelError> {
    match sent {
        Ok(()) => Ok(true),
        Err(error @ PanelError::Jpeg(JpegError::TooLarge { .. })) => {
            job.observer.event(PanelEvent::Dropped(&error));
            Ok(false)
        }
        Err(error) => Err(error),
    }
}

/// Asks for the picture. A renderer that panics is a renderer that failed: the
/// panel must still get its exit sequence and be restarted.
fn draw(feed: &mut dyn PanelFeed, plan: &FramePlan) -> Result<Option<Arc<Frame>>, PanelError> {
    catch_unwind(AssertUnwindSafe(|| feed.frame(plan)))
        .map_err(|_| PanelError::Draw("the renderer panicked".to_owned()))?
        .map_err(PanelError::Draw)
}
