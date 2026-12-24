//! What the manager and the thread of a host share. Every event of a host is sent while its
//! lock is held, so once a host is retired nothing of it can follow.

use std::collections::BTreeMap;
use std::io::Write;
use std::sync::mpsc::Sender;
use std::sync::{Mutex, MutexGuard, PoisonError};

use super::handshake::apply_resize;
use super::{HostEvent, HostState};
use crate::{Client, ConfigProperty, Container, Notification, Performance, PluginMetadata};

/// The client of a running host.
pub(super) type HostClient = Client<Box<dyn Write + Send>>;

/// The connection of the current run.
#[derive(Clone)]
pub(super) struct Link {
    pub(super) client: HostClient,
    pub(super) pid: u32,
}

struct Cell {
    retired: bool,
    state: HostState,
    link: Option<Link>,
    plugins: Vec<PluginMetadata>,
    performance: Vec<Performance>,
}

pub(super) struct Slot {
    key: String,
    events: Sender<HostEvent>,
    cell: Mutex<Cell>,
}

impl Slot {
    pub(super) fn new(key: String, events: Sender<HostEvent>) -> Self {
        let cell = Mutex::new(Cell {
            retired: false,
            state: HostState::Starting,
            link: None,
            plugins: Vec::new(),
            performance: Vec::new(),
        });
        Self { key, events, cell }
    }

    fn cell(&self) -> MutexGuard<'_, Cell> {
        self.cell.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The cell, unless the host is retired.
    fn live(&self) -> Option<MutexGuard<'_, Cell>> {
        Some(self.cell()).filter(|cell| !cell.retired)
    }

    fn emit(&self, event: HostEvent) {
        // The receiver is gone only when the program is closing.
        let _ = self.events.send(event);
    }

    fn change(&self, cell: &mut Cell, state: HostState) {
        cell.state = state.clone();
        let key = self.key.clone();
        self.emit(HostEvent::State { key, state });
    }

    pub(super) fn set_state(&self, state: HostState) {
        if let Some(mut cell) = self.live() {
            self.change(&mut cell, state);
        }
    }

    pub(super) fn loaded(
        &self,
        link: Link,
        plugins: Vec<PluginMetadata>,
        containers: BTreeMap<String, Vec<Container>>,
    ) {
        let Some(mut cell) = self.live() else {
            return;
        };
        cell.link = Some(link);
        cell.plugins.clone_from(&plugins);
        let key = self.key.clone();
        self.emit(HostEvent::Loaded {
            key,
            plugins,
            containers,
        });
        self.change(&mut cell, HostState::Running);
    }

    fn unload(&self, cell: &mut Cell) {
        cell.link = None;
        cell.performance.clear();
        if cell.plugins.is_empty() {
            return;
        }
        let plugin_ids = cell.plugins.drain(..).map(|plugin| plugin.id).collect();
        let key = self.key.clone();
        self.emit(HostEvent::Unloaded { key, plugin_ids });
    }

    /// The current run has failed.
    pub(super) fn lost(&self) {
        if let Some(mut cell) = self.live() {
            self.unload(&mut cell);
        }
    }

    /// The host is being stopped: unloads at once and silences what follows.
    pub(super) fn retire(&self) {
        if let Some(mut cell) = self.live() {
            self.unload(&mut cell);
            self.change(&mut cell, HostState::Off);
            cell.retired = true;
        }
    }

    pub(super) fn notify(&self, notification: Notification) {
        let Some(mut cell) = self.live() else {
            return;
        };
        match &notification {
            Notification::Performance(samples) => cell.performance.clone_from(samples),
            Notification::ImageResize { plugin_id, image } => {
                apply_resize(&mut cell.plugins, plugin_id, image);
            }
            _ => {}
        }
        let key = self.key.clone();
        self.emit(HostEvent::Notification { key, notification });
    }

    pub(super) fn bad_message(&self, reason: String) {
        if self.live().is_some() {
            let key = self.key.clone();
            self.emit(HostEvent::BadMessage { key, reason });
        }
    }

    pub(super) fn state(&self) -> HostState {
        self.cell().state.clone()
    }

    pub(super) fn link(&self) -> Option<Link> {
        self.cell().link.clone()
    }

    pub(super) fn plugins(&self) -> Vec<PluginMetadata> {
        self.cell().plugins.clone()
    }

    pub(super) fn performance(&self) -> Vec<Performance> {
        self.cell().performance.clone()
    }

    pub(super) fn store_settings(&self, plugin_id: &str, settings: &[ConfigProperty]) {
        let mut cell = self.cell();
        let plugin = cell
            .plugins
            .iter_mut()
            .find(|plugin| plugin.id == plugin_id);
        if let Some(plugin) = plugin {
            plugin.config_properties = settings.to_vec();
        }
    }
}
