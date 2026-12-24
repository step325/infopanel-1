//! A service in the background, on a thread of its own (`BackgroundTask.cs`): a second
//! start and a second stop do nothing, and one that ended by itself can be started
//! again. Unlike the original, which waits for ever (`BackgroundTask.cs:58`), a stop has a
//! time limit.

use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread::{Builder, JoinHandle};
use std::time::Duration;

use thiserror::Error;

/// How long dropping a service waits for its thread.
const DROP_LIMIT: Duration = Duration::from_secs(5);

/// Why a service could not start or did not stop as asked.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ServiceError {
    /// The thread could not be created.
    #[error("the {0} service cannot start: {1}")]
    Spawn(&'static str, String),
    /// The thread is still busy; it was left to finish by itself.
    #[error("the {0} service did not stop in time")]
    Timeout(&'static str),
    /// The thread ended abnormally.
    #[error("the {0} service died")]
    Died(&'static str),
}

/// A request to end, which whoever has to end can wait for. Clones share it.
#[derive(Debug, Clone, Default)]
pub struct Cancel(Arc<(Mutex<bool>, Condvar)>);

impl Cancel {
    /// Asks to end.
    pub fn cancel(&self) {
        *self.0.0.lock().unwrap_or_else(PoisonError::into_inner) = true;
        self.0.1.notify_all();
    }

    /// Sleeps until asked to end, `limit` at most; says whether it was asked.
    pub fn wait(&self, limit: Duration) -> bool {
        let asked = self.0.0.lock().unwrap_or_else(PoisonError::into_inner);
        let waited = self.0.1.wait_timeout_while(asked, limit, |asked| !*asked);
        *waited.unwrap_or_else(PoisonError::into_inner).0
    }

    /// Whether it was asked to end.
    pub fn is_cancelled(&self) -> bool {
        self.wait(Duration::ZERO)
    }
}

struct Running {
    cancel: Cancel,
    finished: Receiver<()>,
    thread: JoinHandle<()>,
}

/// One background service.
pub struct Service {
    name: &'static str,
    running: Option<Running>,
}

impl Service {
    /// A service that is not running.
    pub fn new(name: &'static str) -> Self {
        Self {
            name,
            running: None,
        }
    }

    /// Whether its thread runs and has not been asked to end.
    pub fn is_running(&self) -> bool {
        self.running
            .as_ref()
            .is_some_and(|run| !run.thread.is_finished() && !run.cancel.is_cancelled())
    }

    /// Runs `body` on a new thread; `false`, doing nothing, when it runs already.
    pub fn start(
        &mut self,
        body: impl FnOnce(Cancel) + Send + 'static,
    ) -> Result<bool, ServiceError> {
        if self.is_running() {
            return Ok(false);
        }
        let cancel = Cancel::default();
        let given = cancel.clone();
        let (finish, finished) = channel::<()>();
        let run = move || {
            body(given);
            drop(finish);
        };
        let thread = Builder::new()
            .name(self.name.to_owned())
            .spawn(run)
            .map_err(|error| ServiceError::Spawn(self.name, error.to_string()))?;
        self.running = Some(Running {
            cancel,
            finished,
            thread,
        });
        Ok(true)
    }

    /// Asks the thread to end and waits for it, `limit` at most.
    pub fn stop(&mut self, limit: Duration) -> Result<(), ServiceError> {
        let Some(run) = self.running.take() else {
            return Ok(());
        };
        run.cancel.cancel();
        // The sender goes away when the body ends, also by a panic.
        if run.finished.recv_timeout(limit) == Err(RecvTimeoutError::Timeout) {
            return Err(ServiceError::Timeout(self.name));
        }
        run.thread.join().map_err(|_| ServiceError::Died(self.name))
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        // Nothing to do about a failure here; `stop` reports it.
        let _ = self.stop(DROP_LIMIT);
    }
}
