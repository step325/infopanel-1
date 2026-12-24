//! What could not be drawn goes to the log once, not at every frame.

use std::collections::HashSet;

use ip_render::{ImageLoadError, ItemFailure, RenderError};

use crate::logging::Log;

const SOURCE: &str = "drawing";
/// Past this many different messages they are forgotten, and may be told again.
const REMEMBERED: usize = 1000;

/// The messages already told.
#[derive(Default)]
pub(super) struct Reports(HashSet<String>);

impl Reports {
    fn once(&mut self, log: &Log, message: String) {
        if self.0.len() >= REMEMBERED {
            self.0.clear();
        }
        if !self.0.contains(&message) {
            log.error(SOURCE, &message);
            self.0.insert(message);
        }
    }

    pub(super) fn failures(&mut self, log: &Log, profile: &str, failures: &[ItemFailure]) {
        for failure in failures {
            let ItemFailure { name, error } = failure;
            self.once(
                log,
                format!("{profile:?}: element {name:?} left out: {error}"),
            );
        }
    }

    pub(super) fn frame(&mut self, log: &Log, profile: &str, error: &RenderError) {
        self.once(log, format!("{profile:?} cannot be drawn: {error}"));
    }

    /// The renderer tells each failed load once: all of them are written.
    pub(super) fn images(&mut self, log: &Log, errors: Vec<ImageLoadError>) {
        for ImageLoadError { source, reason } in errors {
            log.warning(SOURCE, &format!("picture not loaded: {source}: {reason}"));
        }
    }
}
