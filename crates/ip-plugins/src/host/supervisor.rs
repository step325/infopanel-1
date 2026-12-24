//! The thread that keeps the host of one plugin folder alive.

use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use super::connect::open;
use super::serve::{End, handshake, serve, shutdown};
use super::session::{Context, Signal};
use super::slot::Link;
use super::{HostState, Restarts};

/// Runs hosts one after the other until told to stop or until the restarts are used up.
/// `previous` disconnects when the earlier thread of this folder has ended; `_done` does the
/// same for the next one.
pub(super) fn supervise(context: &Context, previous: Option<Receiver<()>>, _done: Sender<()>) {
    if let Some(previous) = previous {
        let limits = context.timings;
        let _ = previous.recv_timeout(limits.shutdown + limits.exit + limits.exit);
    }
    let mut restarts = Restarts::new(context.timings.restart);
    // A stop sent while waiting for the earlier host.
    if !wait(context, Duration::ZERO) {
        return;
    }
    for run in 0_u64.. {
        context.slot.set_state(HostState::Starting);
        let End::Lost { why, healthy } = one_run(context, run) else {
            return;
        };
        context.slot.lost();
        let Some(delay) = restarts.after_run(healthy) else {
            return context.slot.set_state(HostState::Failed { reason: why });
        };
        let reason = why;
        context
            .slot
            .set_state(HostState::Restarting { reason, delay });
        if !wait(context, delay) {
            return;
        }
    }
}

/// One host from launch to end; no process is left when it returns.
fn one_run(context: &Context, run: u64) -> End {
    let mut running = match open(context, run) {
        Ok(running) => running,
        Err(end) => return end,
    };
    let (plugins, containers) = match handshake(context, run) {
        Ok(loaded) => loaded,
        Err(end) => {
            running.process.kill();
            return end;
        }
    };
    let link = Link {
        client: running.client.clone(),
        pid: running.process.id(),
    };
    context.slot.loaded(link, plugins, containers);
    let end = serve(context, run, &mut running);
    match end {
        End::Stopped => shutdown(context, &mut running),
        End::Lost { .. } => running.process.kill(),
    }
    end
}

/// Waits before a restart; `false` if the manager asked to stop meanwhile.
fn wait(context: &Context, delay: Duration) -> bool {
    let start = Instant::now();
    loop {
        let left = delay.saturating_sub(start.elapsed());
        match context.signals.recv_timeout(left) {
            Ok(Signal::Stop) | Err(RecvTimeoutError::Disconnected) => return false,
            // What is left of the run that has just ended.
            Ok(_) => {}
            Err(RecvTimeoutError::Timeout) => return true,
        }
    }
}
