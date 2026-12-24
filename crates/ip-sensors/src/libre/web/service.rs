//! The handle of the reader: start, status and a stop with a time limit.

use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use super::client::Client;
use super::poll::Poller;
use super::status::Shared;
use super::{WebSource, WebStatus, WebTimings};
use crate::SensorStore;
use crate::libre::service::join_within;
use crate::libre::{Catalog, STOP_LIMIT, ServiceError};

/// A thread feeding the Libre block of the store from an external LibreHardwareMonitor.
#[derive(Debug)]
pub struct WebService {
    stop: Sender<()>,
    finished: Receiver<()>,
    thread: Option<JoinHandle<()>>,
    shared: Shared,
}

impl WebService {
    /// Keeps the sensors of `source` in `store`.
    pub fn start(source: WebSource, store: Arc<SensorStore>) -> Result<Self, ServiceError> {
        Self::start_with(source, store, WebTimings::default())
    }

    /// The same, with other time limits.
    pub fn start_with(
        source: WebSource,
        store: Arc<SensorStore>,
        timings: WebTimings,
    ) -> Result<Self, ServiceError> {
        let (stop, stopped) = mpsc::channel();
        let (finish, finished) = mpsc::channel();
        let shared = Shared::default();
        let poller = Poller {
            client: Client::new(source, timings.timeout),
            store,
            timings,
            shared: shared.clone(),
            stop: stopped,
        };
        let thread = thread::Builder::new()
            .name("libre-web".to_owned())
            .spawn(move || {
                poller.run();
                let _ = finish.send(());
            })?;
        Ok(Self {
            stop,
            finished,
            thread: Some(thread),
            shared,
        })
    }

    /// The state of the connection and its last error.
    pub fn status(&self) -> WebStatus {
        self.shared.status()
    }

    /// The hardware and sensors of the external program, while it answers.
    pub fn catalog(&self) -> Option<Arc<Catalog>> {
        self.shared.catalog()
    }

    /// Stops reading, waiting at most `limit`.
    pub fn stop(mut self, limit: Duration) -> Result<(), ServiceError> {
        self.halt(limit)
    }

    fn halt(&mut self, limit: Duration) -> Result<(), ServiceError> {
        let Some(thread) = self.thread.take() else {
            return Ok(());
        };
        let _ = self.stop.send(());
        join_within(thread, &self.finished, limit)
    }
}

impl Drop for WebService {
    fn drop(&mut self) {
        // Nothing to do about a failure here; `stop` reports it.
        let _ = self.halt(STOP_LIMIT);
    }
}
