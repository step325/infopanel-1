//! Following a loaded host: its notifications and its end.

use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};

use super::connect::Running;
use super::session::{Context, Signal};

/// Why a run ended.
pub(super) enum End {
    /// The manager asked for it.
    Stopped,
    /// The host failed after having been loaded for `healthy`.
    Lost { why: String, healthy: Duration },
}

impl End {
    /// A failure before the plugins were loaded.
    pub(super) fn lost(why: impl Into<String>) -> Self {
        Self::Lost {
            why: why.into(),
            healthy: Duration::ZERO,
        }
    }
}

/// Passes on what a loaded host says until it fails or is to be stopped.
pub(super) fn serve(context: &Context, run: u64, running: &mut Running) -> End {
    let since = Instant::now();
    let lost = |why: &str| End::Lost {
        why: why.to_owned(),
        healthy: since.elapsed(),
    };
    loop {
        if running.client.is_broken() {
            return lost("cannot write to the host");
        }
        match context.signals.recv_timeout(context.timings.poll) {
            Ok(Signal::Told(of, Ok(notification))) if of == run => {
                context.slot.notify(notification);
            }
            Ok(Signal::Told(of, Err(error))) if of == run => {
                context.slot.bad_message(error.to_string());
            }
            Ok(Signal::Closed(of)) if of == run => return lost("the host closed the pipe"),
            Ok(Signal::Stop) | Err(RecvTimeoutError::Disconnected) => return End::Stopped,
            Ok(_) => {}
            // Something else may hold the pipe of a process that has ended.
            Err(RecvTimeoutError::Timeout) => {
                if running.process.wait(Duration::ZERO) {
                    return lost("the host process ended");
                }
            }
        }
    }
}

/// Asks a loaded host to leave. The separate host closes the pipe instead of answering and
/// then exits by itself. One that answers stays until the app closes its pipe
/// (`Program.cs:80-84`), so it is killed at once, as the original does
/// (`PluginHostConnection.cs:205-217`); so is one that does neither.
///
/// A deviation: the original's limit on `ShutdownAsync` ends nothing once the request is
/// out, so it waits for a slow `Close()` however long (observed,
/// `tools/oracle/plugin-limits`). Here the wait ends at
/// [`Timings::shutdown`](super::Timings) and the host is killed (08, 6.5 point 13): a
/// plugin still saving then loses what it had not written.
pub(super) fn shutdown(context: &Context, running: &mut Running) {
    let limits = context.timings;
    let asked = running.client.shutdown();
    let answered = asked.and_then(|call| call.wait_answered(limits.shutdown));
    let leaving = matches!(answered, Ok(false)) && running.process.wait(limits.exit);
    if !leaving {
        running.process.kill();
    }
}
