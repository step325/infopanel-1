//! What the service says about itself.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::WebError;
use crate::libre::Catalog;

/// Whether the external program is being read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum WebState {
    /// The first answer is awaited.
    #[default]
    Connecting,
    /// Its sensors are in the store.
    Connected {
        /// Version of the external program; `None` before 0.9.7, which does not declare it.
        version: Option<String>,
    },
    /// The last attempt failed; it will be tried again.
    Unavailable,
    /// It was asked to stop.
    Stopped,
}

/// The state of the service and what went wrong.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WebStatus {
    /// Whether the external program is being read.
    pub state: WebState,
    /// Why the last attempt failed; `None` once one succeeds.
    pub last_error: Option<WebError>,
}

#[derive(Debug, Default)]
struct Inner {
    status: WebStatus,
    catalog: Option<Arc<Catalog>>,
}

/// The state shared between the service and its thread.
#[derive(Debug, Clone, Default)]
pub(super) struct Shared(Arc<Mutex<Inner>>);

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn status(&self) -> WebStatus {
        self.lock().status.clone()
    }

    pub(super) fn catalog(&self) -> Option<Arc<Catalog>> {
        self.lock().catalog.clone()
    }

    pub(super) fn connected(&self, version: Option<String>, catalog: Arc<Catalog>) {
        let mut inner = self.lock();
        inner.status.state = WebState::Connected { version };
        inner.status.last_error = None;
        inner.catalog = Some(catalog);
    }

    pub(super) fn unavailable(&self, error: WebError) {
        let mut inner = self.lock();
        inner.status.state = WebState::Unavailable;
        inner.status.last_error = Some(error);
        inner.catalog = None;
    }

    pub(super) fn stopped(&self) {
        let mut inner = self.lock();
        inner.status.state = WebState::Stopped;
        inner.catalog = None;
    }
}
