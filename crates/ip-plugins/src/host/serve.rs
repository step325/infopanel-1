//! Following a connected host: the handshake, its notifications and its end.

use std::collections::BTreeMap;
use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};

use super::connect::Running;
use super::handshake::Handshake;
use super::session::{Context, Signal};
use crate::{Container, PluginMetadata};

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

type Loaded = (Vec<PluginMetadata>, BTreeMap<String, Vec<Container>>);

/// Waits for the plugins of a new host.
pub(super) fn handshake(context: &Context, run: u64) -> Result<Loaded, End> {
    let mut handshake = Handshake::default();
    // Runs from the answer, for the notification that should have preceded it.
    let mut deadline: Option<Instant> = None;
    while !handshake.is_complete() {
        let left = deadline.map(|end| end.saturating_duration_since(Instant::now()));
        match context
            .signals
            .recv_timeout(left.unwrap_or(context.timings.poll))
        {
            Ok(Signal::Answered(of, answer)) if of == run => {
                let answer = answer.map_err(|e| End::lost(format!("cannot initialize: {e}")))?;
                handshake.answered(answer);
                deadline = Some(Instant::now() + context.timings.loaded);
            }
            Ok(Signal::Told(of, Ok(notification))) if of == run => {
                if let Some(other) = handshake.take(notification) {
                    context.slot.notify(other);
                }
            }
            Ok(Signal::Told(of, Err(error))) if of == run => {
                context.slot.bad_message(error.to_string());
            }
            Ok(Signal::Closed(of)) if of == run => {
                return Err(End::lost("the host closed the pipe"));
            }
            Ok(Signal::Stop) | Err(RecvTimeoutError::Disconnected) => return Err(End::Stopped),
            Ok(_) => {}
            Err(RecvTimeoutError::Timeout) if deadline.is_some() => break,
            Err(RecvTimeoutError::Timeout) => {}
        }
    }
    let missing = || End::lost("the host did not answer");
    handshake.finish().ok_or_else(missing)
}

/// Passes on what a loaded host says until it fails or is to be stopped.
pub(super) fn serve(context: &Context, run: u64, running: &mut Running) -> End {
    let since = Instant::now();
    let lost = |why: &str| End::Lost {
        why: why.to_owned(),
        healthy: since.elapsed(),
    };
    loop {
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

/// Asks a loaded host to leave. The separate host closes the pipe instead of answering,
/// which counts as done; one that does neither, or stays, is killed.
pub(super) fn shutdown(context: &Context, running: &mut Running) {
    let limits = context.timings;
    let asked = running.client.shutdown();
    let answered = asked.and_then(|call| call.wait(limits.shutdown));
    if answered.is_err() || !running.process.wait(limits.exit) {
        running.process.kill();
    }
}
