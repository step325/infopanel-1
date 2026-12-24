//! The life of one panel, the same for every family: open, stream, close, and
//! again after a failure.

mod backoff;
mod shown;
mod stream;

use std::time::Duration;

use backoff::Backoff;

use crate::{PanelDriver, PanelError, PanelEvent, PanelFeed, PanelObserver, RunContext};

/// The waits of the lifecycle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LifecyclePolicy {
    /// Wait before the first opening.
    pub start_delay: Duration,
    /// Waits after successive failures; the last one repeats. A frame that
    /// leaves starts them over.
    pub retry_delays: Vec<Duration>,
}

impl Default for LifecyclePolicy {
    fn default() -> Self {
        let millis = Duration::from_millis;
        Self {
            start_delay: millis(300),
            retry_delays: vec![millis(1000), millis(1000), millis(1000), millis(5000)],
        }
    }
}

impl LifecyclePolicy {
    /// The waits of the families whose C# supervisor starts a dead panel again
    /// (BeadaPanel, Turing, Lian Li): its second and the 300 ms of the start,
    /// for ever.
    #[must_use]
    pub fn supervised() -> Self {
        Self {
            retry_delays: vec![Duration::from_millis(1300)],
            ..Self::default()
        }
    }
}

/// One panel to run.
pub struct PanelJob<'a> {
    /// Speaks to the panel.
    pub driver: &'a mut dyn PanelDriver,
    /// Gives the pictures and settings.
    pub feed: &'a mut dyn PanelFeed,
    /// Hears what happens.
    pub observer: &'a mut dyn PanelObserver,
}

/// Drives a panel until the stop is raised, waiting as its driver says
/// ([`PanelDriver::lifecycle_policy`]). Meant to own a thread: see
/// [`crate::PanelThread`].
pub fn run_panel(mut job: PanelJob<'_>, context: RunContext<'_>) {
    let policy = job.driver.lifecycle_policy();
    if !context.wait(policy.start_delay) {
        return;
    }
    let mut backoff = Backoff::new(&policy.retry_delays);
    while !context.stop.is_stopped() {
        match connect(&mut job, context, &mut backoff) {
            Ok(()) | Err(PanelError::Stopped) => break,
            Err(error) => job.observer.event(PanelEvent::Failed(&error)),
        }
        let delay = backoff.next_delay();
        if !context.wait(job.driver.retry_delay().unwrap_or(delay)) {
            break;
        }
    }
}

/// One opening, from the handshake to the exit sequence, which is sent however
/// the streaming ends.
fn connect(
    job: &mut PanelJob<'_>,
    context: RunContext<'_>,
    backoff: &mut Backoff<'_>,
) -> Result<(), PanelError> {
    let mut settings = job.feed.settings();
    settings.brightness = settings.brightness.min(100);
    let brightness = settings.brightness;
    let mut session = job.driver.open(settings, context)?;
    job.feed.opened(session.preparer());
    job.observer
        .event(PanelEvent::Opened(session.description()));
    let outcome = stream::stream(job, session.as_mut(), brightness, context, backoff);
    let closed = session.close(&context.farewell());
    job.observer.event(PanelEvent::Closed);
    // After a failure the exit sequence is only an attempt: the cause counts.
    // A stop is not one, and would hide what the exit sequence says.
    match (outcome, closed) {
        (Err(PanelError::Stopped), Err(error)) => Err(error),
        (outcome, closed) => outcome.and(closed),
    }
}
