//! The loop that asks for the tree again and again.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, TryRecvError};
use std::time::Duration;

use super::client::Client;
use super::status::Shared;
use super::{WebError, WebPage};
use crate::libre::{Catalog, UPDATE_INTERVAL};
use crate::{BlockKey, SensorStore};

/// The time limits of the requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WebTimings {
    /// Between an answer and the next request.
    pub interval: Duration,
    /// For a whole request. Keep it under the limit given to stop.
    pub timeout: Duration,
    /// Before trying again after a first failure; each following one doubles it.
    pub retry_first: Duration,
    /// The longest wait between two attempts. There is no last one: the program may be
    /// opened at any time.
    pub retry_max: Duration,
}

impl Default for WebTimings {
    fn default() -> Self {
        Self {
            interval: UPDATE_INTERVAL,
            timeout: Duration::from_secs(4),
            retry_first: Duration::from_secs(2),
            retry_max: Duration::from_secs(30),
        }
    }
}

pub(super) struct Poller {
    pub(super) client: Client,
    pub(super) store: Arc<SensorStore>,
    pub(super) timings: WebTimings,
    pub(super) shared: Shared,
    pub(super) stop: Receiver<()>,
}

impl Poller {
    /// Reads until told to stop; the sensors leave the store with it and at each failure.
    pub(super) fn run(self) {
        let mut last: Option<Arc<Catalog>> = None;
        let mut delay = Duration::ZERO;
        let mut retry = self.timings.retry_first;
        while let Err(RecvTimeoutError::Timeout) = self.stop.recv_timeout(delay) {
            let answer = self.client.fetch().and_then(|body| WebPage::parse(&body));
            // Asked to stop meanwhile: nothing more is published.
            if !matches!(self.stop.try_recv(), Err(TryRecvError::Empty)) {
                break;
            }
            delay = match answer {
                Ok(page) => {
                    last = Some(self.publish(page, last.as_deref()));
                    retry = self.timings.retry_first;
                    self.timings.interval
                }
                Err(error) => {
                    self.lose(error);
                    let wait = retry;
                    retry = retry.saturating_mul(2).min(self.timings.retry_max);
                    wait
                }
            };
        }
        self.store.remove(&BlockKey::Libre);
        self.shared.stopped();
    }

    /// The generation grows only when the hardware or the sensors change.
    fn publish(&self, page: WebPage, last: Option<&Catalog>) -> Arc<Catalog> {
        let version = page.version.clone();
        let (mut catalog, readings) = page.into_readings(1);
        if let Some(last) = last {
            let same = last.hardware == catalog.hardware && last.sensors == catalog.sensors;
            catalog.generation = last.generation + u64::from(!same);
        }
        let catalog = Arc::new(catalog);
        self.store.publish(BlockKey::Libre, readings);
        self.shared.connected(version, Arc::clone(&catalog));
        catalog
    }

    fn lose(&self, error: WebError) {
        self.store.remove(&BlockKey::Libre);
        self.shared.unavailable(error);
    }
}
