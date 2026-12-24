//! The frames of one open panel.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::time::Duration;

use ip_frame::{Frame, JpegError, Rotation};

use super::PanelJob;
use super::backoff::Backoff;
use super::shown::{Fate, Shown};
use crate::{
    FpsCounter, FramePlan, PanelError, PanelEvent, PanelFeed, PanelObserver, PanelSession,
    RepeatPolicy, RunContext,
};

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
    let mut shown = Shown::new(brightness);
    // The serial loop of the C# counts every turn, whether it writes or not, so
    // that a still picture does not freeze the figures.
    let by_turns = session.description().repeat == RepeatPolicy::Skip;
    while !context.stop.is_stopped() {
        let started = context.clock.now();
        let settings = job.feed.settings();
        shown.apply(session, settings, context)?;
        if let Some(took) = show(job, session, &mut shown, settings.rotation, context)? {
            backoff.reset();
            if !by_turns {
                report(job.observer, &mut counter, context.clock.now(), took);
            }
        }
        if by_turns {
            let now = context.clock.now();
            report(job.observer, &mut counter, now, now.saturating_sub(started));
        }
        let fps = settings.target_fps.min(max_fps);
        let period = session
            .description()
            .cadence
            .period(fps, counter.frame_time());
        let spent = context.clock.now().saturating_sub(started);
        let rest = period.saturating_sub(spent);
        if rest > Duration::ZERO && !pass(session, rest, context)? {
            break;
        }
    }
    Ok(())
}

/// Waits out the rest of a turn, letting the session speak if its silence runs
/// out meanwhile. False if the stop ended the wait.
fn pass(
    session: &mut dyn PanelSession,
    rest: Duration,
    context: RunContext<'_>,
) -> Result<bool, PanelError> {
    let end = context.clock.now().saturating_add(rest);
    if let Some(due) = session.idle_deadline().filter(|&due| due < end) {
        if !context.wait(due.saturating_sub(context.clock.now())) {
            return Ok(false);
        }
        session.idle(context)?;
    }
    Ok(context.wait(end.saturating_sub(context.clock.now())))
}

/// Draws and offers the picture of one turn; a turn that sends nothing lets the
/// session speak for itself. Returns the time of the transfer, if any.
fn show(
    job: &mut PanelJob<'_>,
    session: &mut dyn PanelSession,
    shown: &mut Shown,
    rotation: Rotation,
    context: RunContext<'_>,
) -> Result<Option<Duration>, PanelError> {
    let plan = session.frame_plan(rotation);
    let picture = match draw(job.feed, &plan)? {
        Some(frame) => Some(frame),
        None => shown.blank(session)?,
    };
    let took = match picture {
        Some(frame) if shown.is_due(session, &frame) => {
            offer(job.observer, session, shown, &frame, context)?
        }
        _ => None,
    };
    if took.is_none() {
        session.idle(context)?;
    }
    Ok(took)
}

/// Counts a frame and tells the figures.
fn report(
    observer: &mut dyn PanelObserver,
    counter: &mut FpsCounter,
    now: Duration,
    took: Duration,
) {
    counter.record(now, took);
    observer.event(PanelEvent::Sent {
        fps: counter.frames_per_second(),
        frame_time: counter.frame_time(),
    });
}

/// Prepares and transfers a frame; returns the time of the transfer alone, which
/// is what the C# measures. None if the picture was not sent because it does not
/// fit its limit or was not encoded, for which a restart would do nothing.
fn offer(
    observer: &mut dyn PanelObserver,
    session: &mut dyn PanelSession,
    shown: &mut Shown,
    frame: &Frame,
    context: RunContext<'_>,
) -> Result<Option<Duration>, PanelError> {
    let sent = session.prepare(frame).and_then(|()| {
        let leaving = context.clock.now();
        session.send(frame, context)?;
        Ok(context.clock.now().saturating_sub(leaving))
    });
    let (fate, error) = match sent {
        Ok(took) => {
            shown.offered(frame, Fate::Sent);
            return Ok(Some(took));
        }
        Err(error @ PanelError::Jpeg(JpegError::TooLarge { .. })) => (Fate::Unfit, error),
        Err(error @ PanelError::Jpeg(JpegError::Encoder(_))) => (Fate::Unencoded, error),
        Err(error) => return Err(error),
    };
    if shown.offered(frame, fate) {
        observer.event(PanelEvent::Dropped(&error));
    }
    Ok(None)
}

/// Asks for the picture. A renderer that panics is a renderer that failed: the
/// panel must still get its exit sequence and be restarted.
fn draw(feed: &mut dyn PanelFeed, plan: &FramePlan) -> Result<Option<Arc<Frame>>, PanelError> {
    catch_unwind(AssertUnwindSafe(|| feed.frame(plan)))
        .map_err(|_| PanelError::Draw("the renderer panicked".to_owned()))?
        .map_err(PanelError::Draw)
}
