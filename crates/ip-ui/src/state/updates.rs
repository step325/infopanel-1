//! The releases of the program.

use ip_plugins::Release;

use super::{AppState, Notice, Request};
use crate::text::updates as text;
use crate::updates::is_newer;

/// What is known of the releases.
#[derive(Debug, Clone, Default)]
pub(crate) struct Updates {
    pub checking: bool,
    /// Newest first, as GitHub lists them; `None` until a check succeeds.
    pub releases: Option<Vec<Release>>,
    /// Why the last check failed.
    pub error: Option<String>,
    /// The version already told to the user.
    announced: Option<String>,
}

impl AppState {
    /// Asks for the releases, unless a check is running: what the program does at
    /// startup and the button of the page.
    pub fn check_updates(&mut self) {
        if !self.updates.checking {
            self.updates.checking = true;
            self.ask(Request::CheckUpdates);
        }
    }

    /// The releases of the fork, newest first, or why they could not be read. A newer
    /// one is told once.
    pub fn updates_checked(&mut self, releases: Result<Vec<Release>, String>) {
        self.updates.checking = false;
        match releases {
            Ok(releases) => {
                self.updates.releases = Some(releases);
                self.updates.error = None;
            }
            Err(reason) => self.updates.error = Some(reason),
        }
        let Some(version) = self.available_update().map(str::to_owned) else {
            return;
        };
        if self.updates.announced.as_ref() != Some(&version) {
            let message = text::ready(&version);
            self.notify(Notice::info(text::AVAILABLE_TITLE, message));
            self.updates.announced = Some(version);
        }
    }

    /// The version of the newest release, when it is newer than the one running.
    pub fn available_update(&self) -> Option<&str> {
        let latest = self.updates.releases.as_ref()?.first()?;
        is_newer(&latest.version, &self.version).then_some(latest.version.as_str())
    }
}
