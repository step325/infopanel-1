//! What is asked of the network and of the system, answered on threads of their own, and
//! what the program cannot do yet.

use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::thread;
use std::time::Instant;

use ip_model::Settings;
use ip_plugins::{Catalog, Category, HttpFetch, RegistryEntry, Release};
use ip_ui::{AppState, Notice, PanelFamily, PluginRequest, Request};

use super::Program;
use crate::latest::Latest;
use crate::mail::Mail;
use crate::panels::Found;

/// Where this program publishes its releases (the page is `ip_ui::RELEASES_URL`).
const REPOSITORY: &str = "step325/infopanel-1";
const PLUGINS_LATER: &str = "Plugins are not connected to the program yet.";

/// What comes back to the interface thread.
pub(super) enum Answer {
    Releases(Result<Vec<Release>, String>),
    Panels(PanelFamily, Result<Found, String>),
    Plugin(PluginRequest),
    /// Something of the system failed, with its title and why.
    Failed(&'static str, String),
}

/// The way an answer goes back.
#[derive(Clone)]
pub(super) struct Reply {
    pub(super) answers: Sender<Answer>,
    pub(super) mail: Mail,
}

impl Reply {
    pub(super) fn send(&self, answer: Answer) {
        // Nobody listens only when the program ends.
        let _ = self.answers.send(answer);
        self.mail.wake();
    }

    /// Runs `work` away from the interface; what it gives, if anything, comes back.
    pub(super) fn after(&self, work: impl FnOnce() -> Option<Answer> + Send + 'static) {
        let reply = self.clone();
        let run = move || {
            if let Some(answer) = work() {
                reply.send(answer);
            }
        };
        if let Err(error) = thread::Builder::new().spawn(run) {
            self.send(Answer::Failed("Not done", error.to_string()));
        }
    }
}

/// Registers the task of the start with Windows, or removes it.
fn register(enabled: bool, delay: i32) -> Result<(), String> {
    let task = ip_platform::Autostart::new();
    let done = if enabled {
        let program = std::env::current_exe().map_err(|error| error.to_string())?;
        task.enable(&program, delay)
    } else {
        task.disable()
    };
    done.map_err(|error| error.to_string())
}

/// The one worker of that task, so that what was asked last is what stays
/// (`ConfigModel.cs:372`).
pub(super) fn startup_task(reply: Reply) -> Latest<(bool, i32)> {
    Latest::new(move |(enabled, delay)| {
        if let Err(why) = register(enabled, delay) {
            reply.send(Answer::Failed("Run on startup", why));
        }
    })
}

fn releases() -> Result<Vec<Release>, String> {
    let program = RegistryEntry {
        repo: REPOSITORY.to_owned(),
        name: "InfoPanel".to_owned(),
        description: String::new(),
        category: Category::Other,
        min_version: None,
        icon: None,
    };
    let catalogue = Catalog::new(Arc::new(HttpFetch::new()));
    let found = catalogue.releases(&program, Instant::now());
    found.map_err(|error| error.to_string())
}

impl Program {
    pub(super) fn reply(&self) -> Reply {
        Reply {
            answers: self.answers.0.clone(),
            mail: self.mail.clone(),
        }
    }

    pub(super) fn ask(&mut self, request: Request) {
        let reply = self.reply();
        match request {
            Request::CheckUpdates => reply.after(|| Some(Answer::Releases(releases()))),
            Request::Discover(family) => {
                let search = self.panels.search();
                reply.after(move || Some(Answer::Panels(family, search.run(family))));
            }
            Request::Plugin(request) => reply.send(Answer::Plugin(request)),
        }
    }

    pub(super) fn answers(&mut self, state: &mut AppState) {
        for answer in self.answers.1.try_iter().collect::<Vec<_>>() {
            match answer {
                Answer::Releases(found) => state.updates_checked(found),
                Answer::Panels(family, found) => self.searched(state, family, found),
                Answer::Plugin(request) => not_yet(state, request),
                Answer::Failed(title, why) => self.failed(state, title, &why),
            }
        }
    }

    /// Starts InfoPanel with Windows as the settings ask (`ConfigModel.cs:370-409`);
    /// nothing elsewhere.
    pub(super) fn autostart(&mut self, settings: &Settings) {
        let wanted = (settings.ui.auto_start, settings.ui.auto_start_delay);
        let before = self.autostart_asked.replace(wanted);
        // At the start a task not asked for is left as it is.
        let unchanged = before == Some(wanted) || (before.is_none() && !wanted.0);
        if unchanged || !cfg!(windows) {
            return;
        }
        if let Err(error) = self.startup.ask(wanted) {
            let why = error.to_string();
            self.reply().send(Answer::Failed("Run on startup", why));
        }
    }
}

/// The plugins are not there yet: whatever waits is told so.
fn not_yet(state: &mut AppState, request: PluginRequest) {
    match request {
        PluginRequest::LoadCatalog => state.catalog_loaded(Err(PLUGINS_LATER.to_owned())),
        PluginRequest::LoadReleases { repo } => {
            state.releases_loaded(&repo, Err(PLUGINS_LATER.to_owned()));
        }
        PluginRequest::Install { entry, .. } => {
            state.install_finished(&entry.repo);
            state.notify(Notice::info("Plugins", PLUGINS_LATER));
        }
        _ => state.notify(Notice::info("Plugins", PLUGINS_LATER)),
    }
}
