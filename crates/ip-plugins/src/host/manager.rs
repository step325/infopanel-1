//! The hosts of all the plugin folders, and which of them the user wants on.

use std::collections::BTreeMap;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use super::gate::Gate;
use super::session::Session;
use super::{HostError, HostEvent, HostLauncher, HostSpec, HostState, Timings};
use crate::PluginMetadata;

/// Time all the hosts together have to leave when the manager is dropped
/// (`PluginProcessManager.cs:94-96`).
const CLOSING: Duration = Duration::from_secs(2);

pub(super) struct Entry {
    pub(super) spec: HostSpec,
    /// What the user wants, whatever the process is doing: only this is saved.
    enabled: bool,
    pub(super) session: Option<Session>,
    /// Disconnects when the last stopped host has ended.
    ending: Option<Receiver<()>>,
}

/// The end of a host that has been removed.
#[derive(Debug)]
pub struct Ending(Option<Receiver<()>>);

impl Ending {
    /// Waits for the process to end, at most `limit`; only then can its files be deleted.
    pub fn wait(self, limit: Duration) -> bool {
        self.0.is_none_or(|done| ended(&done, limit))
    }
}

fn ended(done: &Receiver<()>, limit: Duration) -> bool {
    done.recv_timeout(limit) == Err(RecvTimeoutError::Disconnected)
}

/// Runs one host process per plugin folder.
pub struct HostManager {
    launcher: Arc<dyn HostLauncher>,
    pub(super) timings: Timings,
    events: Sender<HostEvent>,
    gate: Arc<Gate>,
    hosts: Mutex<BTreeMap<String, Entry>>,
}

impl HostManager {
    /// The manager and what it tells, to be read for as long as it lives.
    pub fn new(launcher: Arc<dyn HostLauncher>, timings: Timings) -> (Self, Receiver<HostEvent>) {
        let (events, told) = channel();
        let manager = Self {
            launcher,
            timings,
            events,
            gate: Arc::default(),
            hosts: Mutex::default(),
        };
        (manager, told)
    }

    pub(super) fn hosts(&self) -> MutexGuard<'_, BTreeMap<String, Entry>> {
        self.hosts.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn launcher(&self) -> &Arc<dyn HostLauncher> {
        &self.launcher
    }

    fn start(&self, entry: &mut Entry) -> Result<(), HostError> {
        entry.enabled = true;
        let previous = entry.ending.take();
        let (launcher, gate) = (&self.launcher, &self.gate);
        let session = Session::start(
            &entry.spec,
            launcher,
            gate,
            self.timings,
            &self.events,
            previous,
        )?;
        entry.session = Some(session);
        Ok(())
    }

    fn halt(entry: &mut Entry) {
        if let Some(session) = entry.session.take() {
            entry.ending = Some(session.stop());
        }
    }

    /// Registers a plugin folder, replacing one of the same name, and launches it unless it
    /// is one the user had turned off.
    pub fn add(&self, spec: HostSpec, enabled: bool) -> Result<(), HostError> {
        let mut hosts = self.hosts();
        let key = spec.state_key.clone();
        let mut entry = Entry {
            spec,
            enabled,
            session: None,
            ending: None,
        };
        if let Some(mut old) = hosts.remove(&key) {
            Self::halt(&mut old);
            entry.ending = old.ending;
        }
        let started = if enabled {
            self.start(&mut entry)
        } else {
            Ok(())
        };
        hosts.insert(key, entry);
        started
    }

    /// Turns a plugin on or off. Turning on one that has failed starts it afresh.
    pub fn set_enabled(&self, key: &str, enabled: bool) -> Result<(), HostError> {
        let mut hosts = self.hosts();
        let entry = hosts.get_mut(key).ok_or_else(|| unknown(key))?;
        entry.enabled = enabled;
        let failed = |session: &Session| matches!(session.slot.state(), HostState::Failed { .. });
        if !enabled {
            Self::halt(entry);
        } else if entry.session.as_ref().is_none_or(failed) {
            Self::halt(entry);
            self.start(entry)?;
        }
        Ok(())
    }

    /// Stops the host, if any, and launches a new one.
    pub fn reload(&self, key: &str) -> Result<(), HostError> {
        let mut hosts = self.hosts();
        let entry = hosts.get_mut(key).ok_or_else(|| unknown(key))?;
        Self::halt(entry);
        self.start(entry)
    }

    /// Stops the host and forgets the folder.
    pub fn remove(&self, key: &str) -> Result<Ending, HostError> {
        let mut entry = self.hosts().remove(key).ok_or_else(|| unknown(key))?;
        Self::halt(&mut entry);
        Ok(Ending(entry.ending))
    }

    /// What to write in `plugins.bin`: the plugins the user turned off, not those that
    /// happen not to be running (`PluginMonitor.cs:47-66` saves both).
    pub fn disabled(&self) -> Vec<String> {
        let hosts = self.hosts();
        let off = hosts.iter().filter(|(_, entry)| !entry.enabled);
        off.map(|(key, _)| key.clone()).collect()
    }

    /// Where a host stands; `None` for an unknown one.
    pub fn state(&self, key: &str) -> Option<HostState> {
        let hosts = self.hosts();
        let entry = hosts.get(key)?;
        let session = entry.session.as_ref();
        Some(session.map_or(HostState::Off, |session| session.slot.state()))
    }

    /// The loaded plugins of a folder; empty while it is not running.
    pub fn plugins(&self, key: &str) -> Vec<PluginMetadata> {
        let hosts = self.hosts();
        let session = hosts.get(key).and_then(|entry| entry.session.as_ref());
        session.map_or_else(Vec::new, |session| session.slot.plugins())
    }

    /// Stops every host, all together, and waits for them at most `limit`: what the program
    /// does on closing. Nobody is turned off by it. `false` if some are still leaving, which
    /// the job object ends with the program.
    pub fn stop_all(&self, limit: Duration) -> bool {
        let mut hosts = self.hosts();
        hosts.values_mut().for_each(Self::halt);
        let end = Instant::now() + limit;
        let mut all = true;
        for done in hosts.values().filter_map(|entry| entry.ending.as_ref()) {
            all &= ended(done, end.saturating_duration_since(Instant::now()));
        }
        all
    }
}

pub(super) fn unknown(key: &str) -> HostError {
    HostError::UnknownHost(key.to_owned())
}

impl Drop for HostManager {
    fn drop(&mut self) {
        self.stop_all(CLOSING);
    }
}
