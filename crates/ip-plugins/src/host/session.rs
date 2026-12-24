//! One turning on of a plugin folder: its thread, its shared slot and how to stop it.

use std::io;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

use super::gate::Gate;
use super::slot::Slot;
use super::supervisor::supervise;
use super::{HostError, HostEvent, HostLauncher, HostSpec, Launched, Timings};
use crate::{Notification, PluginMetadata, Result};

/// What the thread of a host waits for; the numbers are those of the run.
pub(super) enum Signal {
    Stop,
    Launched(u64, io::Result<Launched>),
    Told(u64, Result<Notification>),
    Closed(u64),
    Answered(u64, Result<Vec<PluginMetadata>>),
}

/// Everything the thread of a host works with.
pub(super) struct Context {
    pub(super) spec: HostSpec,
    pub(super) launcher: Arc<dyn HostLauncher>,
    pub(super) timings: Timings,
    pub(super) slot: Arc<Slot>,
    pub(super) sender: Sender<Signal>,
    pub(super) signals: Receiver<Signal>,
    pub(super) gate: Arc<Gate>,
    /// Disconnects when this thread and its launch threads are gone. Declared after
    /// `signals`, so that a host still queued there is dropped, and killed, before.
    pub(super) done: Sender<()>,
}

/// The manager's handle on a running thread.
pub(super) struct Session {
    pub(super) slot: Arc<Slot>,
    signals: Sender<Signal>,
    done: Receiver<()>,
}

impl Session {
    /// Starts the thread; its first host waits for `previous` to end.
    pub(super) fn start(
        spec: &HostSpec,
        launcher: &Arc<dyn HostLauncher>,
        gate: &Arc<Gate>,
        timings: Timings,
        events: &Sender<HostEvent>,
        previous: Option<Receiver<()>>,
    ) -> std::result::Result<Self, HostError> {
        let slot = Arc::new(Slot::new(spec.state_key.clone(), events.clone()));
        let (sender, signals) = channel();
        let (ending, done) = channel();
        let context = Context {
            spec: spec.clone(),
            launcher: launcher.clone(),
            timings,
            slot: slot.clone(),
            sender: sender.clone(),
            signals,
            gate: gate.clone(),
            done: ending,
        };
        thread::Builder::new()
            .name("plugin-host".to_owned())
            .spawn(move || supervise(&context, previous))?;
        Ok(Self {
            slot,
            signals: sender,
            done,
        })
    }

    /// Unloads at once and tells the thread to stop its host. What is returned disconnects
    /// when the process has ended.
    pub(super) fn stop(self) -> Receiver<()> {
        self.slot.retire();
        // A thread that has given up is already gone.
        let _ = self.signals.send(Signal::Stop);
        self.done
    }
}
