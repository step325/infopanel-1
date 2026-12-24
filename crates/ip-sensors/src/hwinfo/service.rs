//! The reader's own thread, with a clean stop that never waits beyond a limit.

use std::io;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use thiserror::Error;

use super::connection::{SharedStatus, read_status};
use super::{HwInfoStatus, MemorySource, Monitor};
use crate::SensorStore;

/// How long dropping a service waits for its thread.
pub const STOP_LIMIT: Duration = Duration::from_secs(2);

/// The clock of the loop.
pub trait Pause {
    /// Waits for `delay`; `false` if the loop has to end instead.
    fn pause(&mut self, delay: Duration) -> bool;
}

/// The stop channel is the real clock: a message, or a vanished sender, ends the wait.
impl Pause for Receiver<()> {
    fn pause(&mut self, delay: Duration) -> bool {
        self.recv_timeout(delay) == Err(RecvTimeoutError::Timeout)
    }
}

/// Ticks `monitor` until the clock says to stop, then removes its readings.
pub fn run<S: MemorySource>(monitor: &mut Monitor<S>, clock: &mut impl Pause) {
    while clock.pause(monitor.tick()) {}
    monitor.shutdown();
}

/// The service could not start or did not stop as asked.
#[derive(Debug, Error)]
pub enum ServiceError {
    /// The thread could not be created.
    #[error("cannot start the HWiNFO thread: {0}")]
    Spawn(#[from] io::Error),
    /// The thread is still busy; it was left to finish by itself.
    #[error("the HWiNFO thread did not stop in time")]
    Timeout,
    /// The thread ended abnormally.
    #[error("the HWiNFO thread died")]
    Died,
}

/// A running HWiNFO reader.
#[derive(Debug)]
pub struct HwInfoService {
    stop: Sender<()>,
    finished: Receiver<()>,
    thread: Option<JoinHandle<()>>,
    status: SharedStatus,
}

impl HwInfoService {
    /// Starts reading `source` into `store` on a new thread.
    pub fn start<S>(source: S, store: Arc<SensorStore>) -> Result<Self, ServiceError>
    where
        S: MemorySource + Send + 'static,
    {
        let (stop, mut stopped) = mpsc::channel();
        let (finish, finished) = mpsc::channel();
        let mut monitor = Monitor::new(source, store);
        let status = monitor.shared_status();
        let thread = thread::Builder::new()
            .name("hwinfo".to_owned())
            .spawn(move || {
                run(&mut monitor, &mut stopped);
                let _ = finish.send(());
            })?;
        Ok(Self {
            stop,
            finished,
            thread: Some(thread),
            status,
        })
    }

    /// The connections and the last error.
    pub fn status(&self) -> HwInfoStatus {
        read_status(&self.status)
    }

    /// Stops the thread, waiting for it at most `limit`.
    pub fn stop(mut self, limit: Duration) -> Result<(), ServiceError> {
        self.halt(limit)
    }

    fn halt(&mut self, limit: Duration) -> Result<(), ServiceError> {
        let Some(thread) = self.thread.take() else {
            return Ok(());
        };
        // A failed send means the thread is already gone.
        let _ = self.stop.send(());
        match self.finished.recv_timeout(limit) {
            Ok(()) => thread.join().map_err(|_| ServiceError::Died),
            Err(RecvTimeoutError::Timeout) => Err(ServiceError::Timeout),
            Err(RecvTimeoutError::Disconnected) => Err(ServiceError::Died),
        }
    }
}

impl Drop for HwInfoService {
    fn drop(&mut self) {
        // Nothing to do about a failure here; `stop` reports it.
        let _ = self.halt(STOP_LIMIT);
    }
}
