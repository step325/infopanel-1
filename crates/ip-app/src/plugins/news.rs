//! What the plugin threads tell the interface.

use std::sync::mpsc::Sender;

use ip_plugins::{RegistryEntry, Release};
use ip_ui::{Notice, PluginReplacement};

use crate::logging::Log;
use crate::mail::Mail;

pub(super) const SOURCE: &str = "plugins";

#[derive(Debug)]
pub(crate) enum News {
    /// The cards of the page are to be read again.
    Changed,
    Notice(Notice),
    Catalog(Result<Vec<RegistryEntry>, String>),
    Releases(String, Result<Vec<Release>, String>),
    /// An install of a repository has ended, well or not.
    Installed(String),
    Replace(Box<PluginReplacement>),
}

/// The way to the interface and to the log; clones reach the same ones.
#[derive(Clone)]
pub(super) struct Tell {
    pub(super) news: Sender<News>,
    pub(super) mail: Mail,
    pub(super) log: Log,
}

impl Tell {
    pub(super) fn send(&self, news: News) {
        // Nobody listens only when the program ends.
        let _ = self.news.send(news);
        self.mail.wake();
    }

    pub(super) fn changed(&self) {
        self.send(News::Changed);
    }

    /// Writes a warning, with no user or query of the addresses in it.
    pub(super) fn warning(&self, message: &str) {
        self.log.warning(SOURCE, &crate::redact::words(message));
    }

    /// Writes a warning and shows it.
    pub(super) fn error(&self, title: &str, why: &str) {
        self.warning(&format!("{title}: {why}"));
        self.send(News::Notice(Notice::error(title, why)));
    }

    pub(super) fn success(&self, title: &str, message: String) {
        self.send(News::Notice(Notice::success(title, message)));
    }
}
