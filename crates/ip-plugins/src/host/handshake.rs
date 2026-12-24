//! What is collected between `InitializeAsync` and the moment the plugins are known.

use std::collections::BTreeMap;
use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};

use super::HostState;
use super::connect::Running;
use super::gate::Place;
use super::serve::End;
use super::session::{Context, Signal};
use crate::{Container, ImageDescriptor, Notification, PluginMetadata};

type Containers = BTreeMap<String, Vec<Container>>;

/// What a finished handshake gives.
pub(super) struct Loaded {
    pub(super) plugins: Vec<PluginMetadata>,
    pub(super) containers: Containers,
    /// Values that followed the list, to be told after it.
    pub(super) held: Vec<Notification>,
}

#[derive(Default)]
struct Handshake {
    answer: Option<Vec<PluginMetadata>>,
    loaded: Option<(Vec<PluginMetadata>, Containers)>,
    /// Images that moved before the list of plugins arrived: the original drops these and
    /// keeps the name of a memory already closed (`PluginHostConnection.cs:437`).
    resizes: Vec<(String, ImageDescriptor)>,
    /// Values that arrived after the list and before the answer: nobody knows their entries
    /// yet, while in the original they exist from the list on
    /// (`PluginHostConnection.cs:310-410`).
    held: Vec<Notification>,
}

impl Handshake {
    /// Keeps what belongs to the handshake and gives back any other notification.
    fn take(&mut self, notification: Notification) -> Option<Notification> {
        match notification {
            Notification::PluginsLoaded {
                plugins,
                containers,
            } => self.loaded = Some((plugins, containers)),
            Notification::ImageResize { plugin_id, image } => {
                self.resizes.push((plugin_id, image));
            }
            Notification::SensorUpdate(_) | Notification::Performance(_)
                if self.loaded.is_some() =>
            {
                self.held.push(notification);
            }
            other => return Some(other),
        }
        None
    }

    /// The answer to `InitializeAsync`.
    fn answered(&mut self, plugins: Vec<PluginMetadata>) {
        self.answer = Some(plugins);
    }

    fn is_complete(&self) -> bool {
        self.answer.is_some() && self.loaded.is_some()
    }

    /// The plugins and their containers; without the notification, those of the answer and
    /// no containers, as the original. `None` when the answer never came.
    fn finish(self) -> Option<Loaded> {
        let answer = self.answer?;
        let (mut plugins, containers) = self.loaded.unwrap_or((answer, Containers::new()));
        for (plugin_id, image) in &self.resizes {
            apply_resize(&mut plugins, plugin_id, image);
        }
        Some(Loaded {
            plugins,
            containers,
            held: self.held,
        })
    }
}

/// Waits for the plugins of a new host, for as long as it lives: the limit the original puts
/// on `InitializeAsync` ends nothing once the request is out (observed,
/// `tools/oracle/plugin-limits`). Past `initialize` the start is told to be slow and its
/// place among the starting hosts is given up.
pub(super) fn handshake(
    context: &Context,
    run: u64,
    running: &mut Running,
    place: Place,
) -> Result<Loaded, End> {
    let mut handshake = Handshake::default();
    let mut place = Some(place);
    let start = Instant::now();
    // Runs from the answer, for the notification that should have preceded it.
    let mut deadline: Option<Instant> = None;
    while !handshake.is_complete() && deadline.is_none_or(|end| Instant::now() < end) {
        let slow = deadline.is_none() && start.elapsed() >= context.timings.initialize;
        if slow && place.take().is_some() {
            context.slot.set_state(HostState::StartingSlowly);
        }
        match context.signals.recv_timeout(context.timings.poll) {
            Ok(Signal::Answered(of, answer)) if of == run => {
                let answer = answer.map_err(|e| End::lost(format!("cannot initialize: {e}")))?;
                handshake.answered(answer);
                deadline = Some(Instant::now() + context.timings.loaded);
            }
            Ok(Signal::Told(of, Ok(notification))) if of == run => {
                if let Some(other) = handshake.take(notification) {
                    context.slot.notify(other);
                }
            }
            Ok(Signal::Told(of, Err(error))) if of == run => {
                context.slot.bad_message(error.to_string());
            }
            Ok(Signal::Closed(of)) if of == run => {
                return Err(End::lost("the host closed the pipe"));
            }
            Ok(Signal::Stop) | Err(RecvTimeoutError::Disconnected) => return Err(End::Stopped),
            Ok(_) => {}
            // Something else may hold the pipe of a process that has ended.
            Err(RecvTimeoutError::Timeout) => {
                if running.process.wait(Duration::ZERO) {
                    return Err(End::lost("the host process ended"));
                }
            }
        }
    }
    let missing = || End::lost("the host did not answer");
    handshake.finish().ok_or_else(missing)
}

/// Moves one image to its new memory. The notification carries the id in place of the name,
/// which is kept.
pub(super) fn apply_resize(plugins: &mut [PluginMetadata], plugin_id: &str, to: &ImageDescriptor) {
    let images = plugins
        .iter_mut()
        .filter(|plugin| plugin.id == plugin_id)
        .flat_map(|plugin| &mut plugin.image_descriptors);
    for image in images.filter(|image| image.id == to.id) {
        let name = std::mem::take(&mut image.name);
        *image = to.clone();
        image.name = name;
    }
}
