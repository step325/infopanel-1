//! The connections to HWiNFO, advanced one tick at a time (`HWHash.PollSensorData`).
//!
//! Unlike the C# program the memory is opened again at every tick: HWiNFO closing, even
//! without marking the memory dead, is seen at once.

use std::collections::BTreeMap;
use std::sync::{Arc, PoisonError};
use std::time::Duration;

use super::connection::{SharedStatus, read_status};
use super::copy::stable_copy;
use super::{
    CodePage, Connection, GroupName, HwInfoStatus, Layout, LayoutError, MemorySource, ReadError,
    parse,
};
use crate::{BlockKey, HwInfoKey, SensorStore};

/// Pause between two ticks while connected.
pub const POLL_INTERVAL: Duration = Duration::from_millis(500);
/// Pause after the local memory could not be connected: 1 s more, as in C#.
pub const RETRY_DELAY: Duration = Duration::from_millis(1500);
/// Ticks between two searches for new remote connections (2.5 s).
pub const PROBE_EVERY: u32 = 5;
/// Ticks without a usable copy after which the last values are dropped (5 s).
pub const MAX_BAD_ROUNDS: u32 = 10;
/// Bound on the search for remote connections; C# has none.
pub(crate) const MAX_REMOTES: i32 = 64;

struct Link {
    connection: Connection,
    groups: Vec<GroupName>,
    bad_rounds: u32,
}

#[derive(PartialEq, Eq)]
enum Outcome {
    Live,
    Missing,
    Dead,
    Unreadable,
}

/// Reads HWiNFO from a [`MemorySource`] and publishes into a [`SensorStore`].
pub struct Monitor<S> {
    source: S,
    store: Arc<SensorStore>,
    links: BTreeMap<i32, Link>,
    ticks_since_probe: u32,
    local_error: Option<ReadError>,
    status: SharedStatus,
}

impl<S: MemorySource> Monitor<S> {
    /// A monitor not yet connected.
    pub fn new(source: S, store: Arc<SensorStore>) -> Self {
        Self {
            source,
            store,
            links: BTreeMap::new(),
            ticks_since_probe: 0,
            local_error: None,
            status: SharedStatus::default(),
        }
    }

    /// Does one round of work and tells how long to wait before the next one.
    pub fn tick(&mut self) -> Duration {
        let delay = if self.links.contains_key(&HwInfoKey::LOCAL) {
            self.poll();
            POLL_INTERVAL
        } else if self.refresh(HwInfoKey::LOCAL) == Outcome::Live {
            self.ticks_since_probe = 0;
            self.probe_remotes();
            POLL_INTERVAL
        } else {
            RETRY_DELAY
        };
        self.share_status();
        delay
    }

    /// Forgets every connection and removes its readings from the store.
    pub fn shutdown(&mut self) {
        self.drop_link(HwInfoKey::LOCAL);
        self.share_status();
    }

    /// The connections and the last error, as of the last tick.
    pub fn status(&self) -> HwInfoStatus {
        read_status(&self.status)
    }

    pub(crate) fn shared_status(&self) -> SharedStatus {
        Arc::clone(&self.status)
    }

    fn poll(&mut self) {
        self.ticks_since_probe += 1;
        if self.ticks_since_probe >= PROBE_EVERY {
            self.ticks_since_probe = 0;
            self.probe_remotes();
        }
        let connected: Vec<i32> = self.links.keys().copied().collect();
        for remote in connected {
            // The local connection is -1, so it comes first and takes the others with it.
            if self.links.contains_key(&remote) {
                self.refresh(remote);
            }
        }
    }

    /// Looks for remotes 1, 2, ... and stops at the first that does not exist.
    fn probe_remotes(&mut self) {
        for remote in 1..=MAX_REMOTES {
            if !self.links.contains_key(&remote) && self.refresh(remote) == Outcome::Missing {
                break;
            }
        }
    }

    /// Reads one connection: publishes it, keeps it as it is, or drops it.
    fn refresh(&mut self, remote: i32) -> Outcome {
        let outcome = self.read(remote);
        match outcome {
            Outcome::Live => {}
            Outcome::Missing | Outcome::Dead => self.drop_link(remote),
            Outcome::Unreadable => {
                let bad = self.links.get_mut(&remote).map(|link| {
                    link.bad_rounds += 1;
                    link.bad_rounds
                });
                if bad.is_some_and(|rounds| rounds >= MAX_BAD_ROUNDS) {
                    self.drop_link(remote);
                }
            }
        }
        outcome
    }

    fn read(&mut self, remote: i32) -> Outcome {
        let loaded = self.load(remote);
        if remote == HwInfoKey::LOCAL {
            self.local_error = loaded.as_ref().err().cloned();
        }
        match loaded {
            Ok(layout) => {
                let first = layout.sensors.first().map(|group| &*group.name_default);
                let link = Link {
                    connection: Connection::new(remote, first),
                    groups: GroupName::of(remote, &layout),
                    bad_rounds: 0,
                };
                self.links.insert(remote, link);
                self.store
                    .publish(BlockKey::HwInfo(remote), layout.entries(remote));
                Outcome::Live
            }
            Err(ReadError::Open(_)) => Outcome::Missing,
            Err(ReadError::Layout(LayoutError::Dead)) => Outcome::Dead,
            Err(_) => Outcome::Unreadable,
        }
    }

    /// Opens, copies and parses the memory of one connection.
    fn load(&mut self, remote: i32) -> Result<Layout, ReadError> {
        let memory = self.source.open(remote)?;
        let code_page = CodePage::from_number(self.source.code_page_number()).unwrap_or_default();
        Ok(parse(&stable_copy(&memory)?, code_page)?)
    }

    /// Removes a connection; without the local one the remote ones go too.
    fn drop_link(&mut self, remote: i32) {
        if self.links.remove(&remote).is_none() {
            return;
        }
        if remote == HwInfoKey::LOCAL {
            self.links.clear();
        }
        self.store.remove(&BlockKey::HwInfo(remote));
    }

    fn share_status(&self) {
        let connections = self.links.values().map(|l| l.connection.clone()).collect();
        let groups = self.links.values().flat_map(|link| link.groups.clone());
        let status = HwInfoStatus {
            connections,
            groups: groups.collect(),
            local_error: self.local_error.clone(),
        };
        *self.status.write().unwrap_or_else(PoisonError::into_inner) = status;
    }
}
