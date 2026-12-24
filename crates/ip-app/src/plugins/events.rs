//! What the hosts tell, taken to the sensor store, the images and the log.

use std::collections::HashSet;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex, PoisonError};

use ip_plugins::{HostEvent, HostState, Notification, PluginImages, SensorBridge};

use super::news::Tell;

pub(super) struct Listening {
    pub(super) bridge: Arc<Mutex<SensorBridge>>,
    pub(super) images: Arc<PluginImages>,
    pub(super) tell: Tell,
    /// What has already been said, so that a plugin failing at every update says it once.
    pub(super) said: HashSet<String>,
}

impl Listening {
    /// Follows the hosts until the manager is gone.
    pub(super) fn run(mut self, events: Receiver<HostEvent>) {
        for event in events {
            self.heard(&event);
        }
    }

    fn once(&mut self, text: String) -> Option<String> {
        self.said.insert(text.clone()).then_some(text)
    }

    fn heard(&mut self, event: &HostEvent) {
        for failure in self.images.apply(event) {
            let (plugin, image) = (failure.plugin_id, failure.image_id);
            let said = format!("{plugin}: image {image}: {}", failure.error);
            if let Some(said) = self.once(said) {
                self.tell.warning(&said);
            }
        }
        let mut bridge = self.bridge.lock().unwrap_or_else(PoisonError::into_inner);
        bridge.apply(event);
        drop(bridge);
        match event {
            HostEvent::Notification {
                notification: Notification::PluginError { plugin_id, message },
                ..
            } => {
                if let Some(said) = self.once(format!("{plugin_id}: {message}")) {
                    self.tell.error("Plugin error", &said);
                }
            }
            // Values and consumption come all the time: the page reads them itself.
            HostEvent::Notification { .. } => {}
            HostEvent::BadMessage { key, reason } => {
                self.tell.warning(&format!("{key}: {reason}"));
            }
            HostEvent::State {
                key,
                state: HostState::Failed { reason },
            } => {
                self.tell.warning(&format!("{key}: {reason}"));
                self.tell.changed();
            }
            _ => self.tell.changed(),
        }
    }
}
