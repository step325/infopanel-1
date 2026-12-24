//! What the service says about itself.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::Catalog;

/// Lines of the helper's log that are kept.
const LOG_LINES: usize = 20;
/// Characters kept of each of them.
const LOG_WIDTH: usize = 500;

/// Where the helper is in its life.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum LibreState {
    /// The process is being started.
    #[default]
    Starting,
    /// It introduced itself and is sending readings.
    Running {
        /// Version of LibreHardwareMonitorLib.
        version: String,
        /// Whether it runs as administrator.
        elevated: bool,
    },
    /// It failed and will be started again.
    Waiting,
    /// It was given up: only a new service tries again.
    Failed,
    /// It was asked to stop.
    Stopped,
}

/// The state of the service and what went wrong.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LibreStatus {
    /// Where the helper is in its life.
    pub state: LibreState,
    /// The last error, reported by the helper or met while running it.
    pub last_error: Option<String>,
    /// Restarts made so far.
    pub restarts: u32,
    /// The last lines the helper wrote on its error stream.
    pub log: Vec<String>,
}

#[derive(Debug, Default)]
struct Inner {
    status: LibreStatus,
    log: VecDeque<String>,
    catalog: Option<Arc<Catalog>>,
}

/// The state shared between the service and its threads.
#[derive(Debug, Clone, Default)]
pub(super) struct Shared(Arc<Mutex<Inner>>);

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn status(&self) -> LibreStatus {
        let inner = self.lock();
        let mut status = inner.status.clone();
        status.log = inner.log.iter().cloned().collect();
        status
    }

    pub(super) fn catalog(&self) -> Option<Arc<Catalog>> {
        self.lock().catalog.clone()
    }

    pub(super) fn set_catalog(&self, catalog: Option<Arc<Catalog>>) {
        self.lock().catalog = catalog;
    }

    pub(super) fn set_state(&self, state: LibreState) {
        self.lock().status.state = state;
    }

    pub(super) fn set_error(&self, error: String) {
        self.lock().status.last_error = Some(error);
    }

    pub(super) fn count_restart(&self) {
        let mut inner = self.lock();
        inner.status.restarts = inner.status.restarts.saturating_add(1);
        inner.status.state = LibreState::Waiting;
    }

    pub(super) fn add_log(&self, line: &str) {
        let mut inner = self.lock();
        if inner.log.len() == LOG_LINES {
            inner.log.pop_front();
        }
        inner.log.push_back(line.chars().take(LOG_WIDTH).collect());
    }
}
