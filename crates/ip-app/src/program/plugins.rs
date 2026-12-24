//! The plugins beside the rest of the program: what they tell is put in the page and in
//! the sensor tree.

use std::time::{Duration, Instant};

use ip_ui::AppState;

use super::Program;
use crate::plugins::News;

/// The consumption of the hosts changes this often at most in the page.
const TOLD_EVERY: Duration = Duration::from_millis(500);

impl Program {
    /// Takes what the plugin threads said and fills the page.
    pub(super) fn run_plugins(&mut self, state: &mut AppState, now: Instant) {
        let news = self.plugins.news();
        let due = self
            .plugins_told
            .is_none_or(|told| now.duration_since(told) >= TOLD_EVERY);
        let mut changed = false;
        for one in news {
            match one {
                News::Changed => changed = true,
                News::Notice(notice) => state.notify(notice),
                News::Catalog(registry) => state.catalog_loaded(registry),
                News::Releases(repo, releases) => state.releases_loaded(&repo, releases),
                News::Installed(repo) => state.install_finished(&repo),
                News::Replace(replacement) => state.ask_replace(*replacement),
            }
        }
        if changed || due {
            self.plugins_told = Some(now);
            state.plugins.cards = self.plugins.cards();
            state.plugins.notes = self.plugins.notes();
        }
    }

    /// Stops every plugin host and starts none until
    /// [`resume_plugins`](Program::resume_plugins): for the suspend of the system.
    pub fn suspend_plugins(&mut self) {
        self.plugins.suspend();
    }

    /// Starts again the hosts of the plugins that are on.
    pub fn resume_plugins(&mut self) {
        self.plugins.resume();
    }

    /// Presses a button of a loaded plugin, as the global shortcuts of the stopwatch do
    /// (`PluginMonitor.cs:442-471`).
    pub fn plugin_shortcut(&mut self, plugin_id: &str, method: &str) {
        self.plugins.shortcut(plugin_id, method);
    }
}
