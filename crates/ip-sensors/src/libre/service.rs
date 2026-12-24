//! The handle of the helper: start, settings, status and a stop with a time limit.

use std::io;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use thiserror::Error;

use super::process::Event;
use super::status::Shared;
use super::supervisor::Supervisor;
use super::{Catalog, HelperCommand, LibreSettings, LibreStatus, RestartPolicy};
use crate::SensorStore;

/// How long dropping a service waits for its thread.
pub const STOP_LIMIT: Duration = Duration::from_secs(5);

/// The time limits of the helper.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timings {
    /// From the start of the process to its first message.
    pub hello: Duration,
    /// Between two messages afterwards; opening the computer is inside the first one.
    pub silence: Duration,
    /// For a helper asked to leave, before it is killed.
    pub grace: Duration,
    /// The restarts.
    pub restart: RestartPolicy,
}

impl Default for Timings {
    fn default() -> Self {
        Self {
            hello: Duration::from_secs(30),
            silence: Duration::from_secs(60),
            grace: Duration::from_secs(3),
            restart: RestartPolicy::default(),
        }
    }
}

/// The service could not start or did not stop as asked.
#[derive(Debug, Error)]
pub enum ServiceError {
    /// The thread could not be created.
    #[error("cannot start the LibreHardwareMonitor thread: {0}")]
    Spawn(#[from] io::Error),
    /// The thread is still busy; it was left to finish by itself.
    #[error("the LibreHardwareMonitor thread did not stop in time")]
    Timeout,
    /// The thread ended abnormally.
    #[error("the LibreHardwareMonitor thread died")]
    Died,
}

/// A supervised helper feeding the Libre block of the store.
#[derive(Debug)]
pub struct LibreService {
    events: Sender<Event>,
    finished: Receiver<()>,
    thread: Option<JoinHandle<()>>,
    shared: Shared,
}

impl LibreService {
    /// Starts `command` and keeps its readings in `store`.
    pub fn start(
        command: HelperCommand,
        settings: LibreSettings,
        store: Arc<SensorStore>,
    ) -> Result<Self, ServiceError> {
        Self::start_with(command, settings, store, Timings::default())
    }

    /// The same, with other time limits.
    pub fn start_with(
        command: HelperCommand,
        settings: LibreSettings,
        store: Arc<SensorStore>,
        timings: Timings,
    ) -> Result<Self, ServiceError> {
        let (events, received) = mpsc::channel();
        let (finish, finished) = mpsc::channel();
        let shared = Shared::default();
        let supervisor = Supervisor {
            command,
            settings,
            store,
            timings,
            shared: shared.clone(),
            events: received,
            sender: events.clone(),
        };
        let thread = thread::Builder::new()
            .name("libre".to_owned())
            .spawn(move || {
                supervisor.run();
                let _ = finish.send(());
            })?;
        Ok(Self {
            events,
            finished,
            thread: Some(thread),
            shared,
        })
    }

    /// The state of the helper and its last error.
    pub fn status(&self) -> LibreStatus {
        self.shared.status()
    }

    /// The hardware and sensors of the running helper.
    pub fn catalog(&self) -> Option<Arc<Catalog>> {
        self.shared.catalog()
    }

    /// Switches the disks on or off, now and in the later runs.
    pub fn set_storage(&self, on: bool) {
        // A failed send means the helper was given up.
        let _ = self.events.send(Event::Storage(on));
    }

    /// Stops the helper, waiting at most `limit`.
    pub fn stop(mut self, limit: Duration) -> Result<(), ServiceError> {
        self.halt(limit)
    }

    fn halt(&mut self, limit: Duration) -> Result<(), ServiceError> {
        let Some(thread) = self.thread.take() else {
            return Ok(());
        };
        let _ = self.events.send(Event::Stop);
        join_within(thread, &self.finished, limit)
    }
}

/// Joins a thread that sends on `finished` as its last act, waiting at most `limit`.
pub(super) fn join_within(
    thread: JoinHandle<()>,
    finished: &Receiver<()>,
    limit: Duration,
) -> Result<(), ServiceError> {
    match finished.recv_timeout(limit) {
        Ok(()) => thread.join().map_err(|_| ServiceError::Died),
        Err(RecvTimeoutError::Timeout) => Err(ServiceError::Timeout),
        Err(RecvTimeoutError::Disconnected) => Err(ServiceError::Died),
    }
}

impl Drop for LibreService {
    fn drop(&mut self) {
        // Nothing to do about a failure here; `stop` reports it.
        let _ = self.halt(STOP_LIMIT);
    }
}
