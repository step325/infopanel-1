//! Reading files, downloading and asking the SVG helper on threads of their own, so that
//! a frame never waits. Each of the three has its line and its threads (`pool`), so that
//! what stalls one holds up nothing of the others; downloaded SVG files wait for the
//! helper within bounds, and some threads of the web stay free of it (`room`).

mod fetch;
mod job;
mod pool;
mod room;

use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use ip_svg::{Picture, Reader};

use super::Network;
use super::asset::Prepared;
use job::{Job, Task};
use pool::Pool;

/// What has arrived.
pub(crate) enum Content {
    /// A first load or a refresh: a picture ready to be decoded, or why there is none.
    First(Result<Prepared, String>),
    /// A drawing of an SVG, or why there is none.
    Sized(Result<Picture, String>),
}

/// An answer to a request.
pub(crate) struct Loaded {
    pub(crate) key: String,
    pub(crate) ticket: u64,
    pub(crate) content: Content,
}

/// The requests in flight.
pub(crate) struct Loader {
    sender: Sender<Loaded>,
    receiver: Receiver<Loaded>,
    pool: Pool,
    pub(crate) network: Option<Arc<dyn Network>>,
    pub(crate) svg: Option<Reader>,
    /// Arrived while waiting, not yet taken.
    ready: Vec<Loaded>,
    in_flight: usize,
    tickets: u64,
}

impl Default for Loader {
    fn default() -> Self {
        let (sender, receiver) = channel();
        Self {
            sender,
            receiver,
            pool: Pool::default(),
            network: None,
            svg: None,
            ready: Vec::new(),
            in_flight: 0,
            tickets: 0,
        }
    }
}

impl Loader {
    /// Starts loading `key`; the answer carries the number returned here. `from_assets`
    /// says that the program made the path, as a plain name in the assets folder.
    pub(crate) fn request(&mut self, key: &str, from_assets: bool) -> u64 {
        self.submit(key, Task::First { from_assets })
    }

    /// Starts drawing the SVG `bytes` of `key` at `size`.
    pub(crate) fn redraw(&mut self, key: &str, bytes: Arc<[u8]>, size: (u32, u32)) -> u64 {
        self.submit(key, Task::Sized { bytes, size })
    }

    fn submit(&mut self, key: &str, task: Task) -> u64 {
        self.tickets += 1;
        let job = Job {
            key: key.to_owned(),
            ticket: self.tickets,
            task,
            network: self.network.clone(),
            svg: self.svg.clone(),
        };
        match self.pool.submit(job, &self.sender) {
            Ok(()) => self.in_flight += 1,
            Err(failed) => self.ready.push(failed),
        }
        self.tickets
    }

    fn keep(&mut self, loaded: Loaded) {
        self.in_flight = self.in_flight.saturating_sub(1);
        self.ready.push(loaded);
    }

    /// Whether something asked for has not been taken yet.
    pub(crate) fn pending(&self) -> bool {
        self.in_flight > 0 || !self.ready.is_empty()
    }

    /// What has arrived.
    pub(crate) fn take(&mut self) -> Vec<Loaded> {
        while let Ok(loaded) = self.receiver.try_recv() {
            self.keep(loaded);
        }
        std::mem::take(&mut self.ready)
    }

    /// Waits until everything asked has arrived; `false` when the time runs out.
    pub(crate) fn wait(&mut self, timeout: Duration) -> bool {
        let started = Instant::now();
        while self.in_flight > 0 {
            let left = timeout.saturating_sub(started.elapsed());
            match self.receiver.recv_timeout(left) {
                Ok(loaded) => self.keep(loaded),
                Err(_) => return false,
            }
        }
        true
    }
}

#[cfg(test)]
mod tests;
