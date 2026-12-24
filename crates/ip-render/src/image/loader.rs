//! Reading files and downloading on threads of their own, so that a frame never waits.

use std::fs::File;
use std::io::Read;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::{Duration, Instant};

use ip_paths::is_remote_or_device;
use ip_svg::Reader;

use super::Network;
use super::asset::Prepared;
use super::source::{NOT_LOCAL, is_url};

/// No picture comes close; a larger file is refused rather than held in memory.
const LARGEST: u64 = 256 * 1024 * 1024;

/// A picture ready to be decoded, or why there is none.
pub(crate) struct Loaded {
    pub(crate) key: String,
    pub(crate) ticket: u64,
    pub(crate) content: Result<Prepared, String>,
}

/// The requests in flight.
pub(crate) struct Loader {
    sender: Sender<Loaded>,
    receiver: Receiver<Loaded>,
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
            network: None,
            svg: None,
            ready: Vec::new(),
            in_flight: 0,
            tickets: 0,
        }
    }
}

fn read_file(path: &str) -> Result<Vec<u8>, String> {
    let file = File::open(path).map_err(|error| error.to_string())?;
    let mut bytes = Vec::new();
    let read = file.take(LARGEST + 1).read_to_end(&mut bytes);
    read.map_err(|error| error.to_string())?;
    if bytes.len() as u64 > LARGEST {
        return Err("the file is too large".to_owned());
    }
    Ok(bytes)
}

fn fetch(
    key: &str,
    from_assets: bool,
    network: Option<&Arc<dyn Network>>,
) -> Result<Vec<u8>, String> {
    if !is_url(key) {
        // The last check before the disk for what a profile names. The assets folder
        // is where the program put it, a share included.
        if !from_assets && is_remote_or_device(key) {
            return Err(NOT_LOCAL.to_owned());
        }
        return read_file(key);
    }
    network.ok_or("no network to download from")?.get(key)
}

impl Loader {
    /// Starts loading `key`; the answer carries the number returned here. `from_assets`
    /// says that the program made the path, as a plain name in the assets folder.
    pub(crate) fn request(&mut self, key: &str, from_assets: bool) -> u64 {
        self.tickets += 1;
        let ticket = self.tickets;
        let (sender, network) = (self.sender.clone(), self.network.clone());
        let (owned, svg) = (key.to_owned(), self.svg.clone());
        let spawned = thread::Builder::new()
            .name("image-loader".to_owned())
            .spawn(move || {
                let content = fetch(&owned, from_assets, network.as_ref())
                    .and_then(|bytes| Prepared::new(bytes, svg.as_ref()));
                // The renderer may be gone, and then nobody wants the answer.
                let _ = sender.send(Loaded {
                    key: owned,
                    ticket,
                    content,
                });
            });
        match spawned {
            Ok(_) => self.in_flight += 1,
            Err(error) => self.ready.push(Loaded {
                key: key.to_owned(),
                ticket,
                content: Err(error.to_string()),
            }),
        }
        ticket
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
