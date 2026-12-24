//! What could not be drawn goes to the log once, not at every frame.

use std::collections::HashSet;

use ip_render::{ImageLoadError, ItemFailure, RenderError};

use crate::logging::Log;
use crate::redact::picture_not_loaded;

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

    pub(super) fn panic(&mut self, log: &Log, profile: &str, why: &str) {
        self.once(log, format!("{profile:?}: {why}"));
    }

    /// The renderer tells each failed load once: all of them are written.
    pub(super) fn images(&mut self, log: &Log, errors: Vec<ImageLoadError>) {
        for error in errors {
            log.warning(SOURCE, &picture_not_loaded(&error));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex, PoisonError};
    use std::time::Duration;

    use ip_render::ImageLoadError;

    use super::Reports;
    use crate::logging::{Level, Log};

    #[derive(Clone, Default)]
    struct Console(Arc<Mutex<Vec<u8>>>);

    impl std::io::Write for Console {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            held.extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_picture_that_was_not_loaded_is_logged_without_its_secrets() {
        let console = Console::default();
        let log = Log::silent().echoing_into(Level::Info, console.clone());
        let error = ImageLoadError {
            source: "http://admin:hunter2@cam/a.png?token=s3cret".to_owned(),
            reason: "refused".to_owned(),
        };
        Reports::default().images(&log, vec![error]);
        log.settle(Duration::from_secs(5));
        let held = console.0.lock().unwrap_or_else(PoisonError::into_inner);
        let said = String::from_utf8_lossy(&held);
        assert!(said.contains("http://cam/a.png?***: refused"), "{said}");
    }
}
