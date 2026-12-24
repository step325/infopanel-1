//! What is asked of the network and of the system, answered on threads of their own.

use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::thread;
use std::time::{Duration, Instant};

use ip_plugins::{Catalog, Category, Fetch, RegistryEntry, Release};
use ip_ui::{AppState, Notice, PanelFamily, Request};

use super::Program;
use crate::mail::Mail;
use crate::panels::Found;

/// How long a sentence to be read stays on the screen.
const READ_FOR: Duration = Duration::from_secs(15);

/// Where this program publishes its releases (the page is `ip_ui::RELEASES_URL`).
const REPOSITORY: &str = "step325/infopanel-1";

/// What comes back to the interface thread.
pub(super) enum Answer {
    Releases(Result<Vec<Release>, String>),
    Panels(PanelFamily, Result<Found, String>),
    /// Something of the system failed, with its title and why.
    Failed(&'static str, String),
    /// Something the user is to know before going on, with its title.
    Told(&'static str, &'static str),
    /// The task of the start with Windows was removed, with why.
    Revoked(String),
    /// The task of the start with Windows could not be made: why.
    Refused(String),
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

fn releases(fetch: Arc<dyn Fetch>) -> Result<Vec<Release>, String> {
    let program = RegistryEntry {
        repo: REPOSITORY.to_owned(),
        name: "InfoPanel".to_owned(),
        description: String::new(),
        category: Category::Other,
        min_version: None,
        icon: None,
    };
    let catalogue = Catalog::new(fetch);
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
            Request::CheckUpdates => {
                let fetch = self.system.fetch.clone();
                reply.after(move || Some(Answer::Releases(releases(fetch))));
            }
            Request::Discover(family) => {
                let search = self.panels.search();
                reply.after(move || Some(Answer::Panels(family, search.run(family))));
            }
            Request::Plugin(request) => self.plugins.ask(request),
        }
    }

    pub(super) fn answers(&mut self, state: &mut AppState) {
        for answer in self.answers.1.try_iter().collect::<Vec<_>>() {
            match answer {
                Answer::Releases(found) => {
                    state.updates_checked(found);
                    self.system.releases_checked(state.available_update());
                }
                Answer::Panels(family, found) => self.searched(state, family, found),
                Answer::Failed(title, why) => self.failed(state, title, &why),
                Answer::Told(title, said) => {
                    let mut notice = Notice::info(title, said);
                    notice.duration = READ_FOR;
                    state.notify(notice);
                }
                Answer::Revoked(why) => self.startup_revoked(state, why),
                Answer::Refused(why) => self.startup_refused(state, &why),
            }
        }
    }
}
