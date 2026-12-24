//! What could not be drawn goes to the log once, not at every frame.

use std::collections::HashSet;

use ip_render::{ImageLoadError, ItemFailure, RenderError};
use ip_video::VideoError;

use crate::logging::Log;
use crate::redact::picture_not_loaded;

const SOURCE: &str = "drawing";
/// Past this many different messages they are forgotten, and may be told again.
const REMEMBERED: usize = 1000;

/// The messages already told.
#[derive(Default)]
pub(super) struct Reports {
    told: HashSet<String>,
    /// That there is no `ffmpeg` has been said, and is not said again.
    no_videos: bool,
}

impl Reports {
    fn once(&mut self, log: &Log, message: String) {
        if self.told.len() >= REMEMBERED {
            self.told.clear();
        }
        if !self.told.contains(&message) {
            log.error(SOURCE, &message);
            self.told.insert(message);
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

    /// The renderer tells each failed load once: all of them are written, but those of a
    /// computer with no `ffmpeg`, which are one thing to say however many videos meet
    /// it. Why no video can be played, the first time that is found out.
    pub(super) fn images(&mut self, log: &Log, errors: Vec<ImageLoadError>) -> Option<String> {
        let missing = VideoError::FfmpegNotFound.to_string();
        let mut found = None;
        for error in errors {
            if error.reason != missing {
                log.warning(SOURCE, &picture_not_loaded(&error));
            } else if !std::mem::replace(&mut self.no_videos, true) {
                log.warning(SOURCE, &format!("videos are not played: {missing}"));
                found = Some(missing.clone());
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex, PoisonError};
    use std::time::Duration;

    use ip_render::ImageLoadError;
    use ip_video::VideoError;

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
        assert_eq!(Reports::default().images(&log, vec![error]), None);
        log.settle(Duration::from_secs(5));
        let held = console.0.lock().unwrap_or_else(PoisonError::into_inner);
        let said = String::from_utf8_lossy(&held);
        assert!(said.contains("http://cam/a.png?***: refused"), "{said}");
    }

    #[test]
    fn a_missing_ffmpeg_is_said_once_however_many_videos_meet_it() {
        let console = Console::default();
        let log = Log::silent().echoing_into(Level::Info, console.clone());
        let missing = VideoError::FfmpegNotFound.to_string();
        let of = |name: &str| ImageLoadError {
            source: name.to_owned(),
            reason: missing.clone(),
        };
        let mut reports = Reports::default();
        let first = reports.images(&log, vec![of("a.mp4"), of("b.mp4")]);
        assert_eq!(first, Some(missing.clone()));
        assert_eq!(reports.images(&log, vec![of("a.mp4")]), None);
        log.settle(Duration::from_secs(5));
        let held = console.0.lock().unwrap_or_else(PoisonError::into_inner);
        let said = String::from_utf8_lossy(&held);
        assert_eq!(said.matches(&missing).count(), 1, "{said}");
        assert_eq!(missing.contains("PATH"), cfg!(not(windows)));
    }
}
