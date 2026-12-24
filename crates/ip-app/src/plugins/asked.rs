//! What is asked of the plugins: each request goes to the thread that does it.

use ip_ui::PluginRequest;

use super::Plugins;
use super::book::Pending;
use super::workers::{Call, Job};

impl Plugins {
    pub(super) fn job(&self, job: Job) {
        // The worker is there as long as this is.
        let _ = self.files.send(job);
    }

    fn call(&self, call: Call) {
        let _ = self.calls.send(call);
    }

    /// Does what the plugins page asks; what it shows changes at once.
    pub(crate) fn ask(&self, request: PluginRequest) {
        match request {
            PluginRequest::Enable { key, on } => {
                self.shared.book().off.set_enabled(&key, on);
                self.job(Job::Switch { key, on });
            }
            PluginRequest::Reload { key } => self.job(Job::Reload(key)),
            PluginRequest::Action {
                key,
                plugin_id,
                method,
            } => self.call(Call::Action {
                key,
                plugin_id,
                method,
            }),
            PluginRequest::Setting {
                key,
                plugin_id,
                property,
                value,
            } => self.set(Pending {
                key,
                plugin_id,
                property,
                value,
            }),
            PluginRequest::Uninstall { key } => {
                self.shared.book().busy.insert(key.clone());
                self.job(Job::Uninstall(key));
            }
            PluginRequest::Import { zip } => self.job(Job::Import(zip)),
            PluginRequest::LoadCatalog => self.listed.load(&self.shared),
            PluginRequest::LoadReleases { repo } => self.listed.releases(&self.shared, repo),
            PluginRequest::Install {
                entry,
                release,
                replace,
            } => self.job(Job::Install {
                entry,
                release,
                replace,
            }),
        }
    }

    /// Keeps the new value on the page until the host answers.
    fn set(&self, sent: Pending) {
        let mut book = self.shared.book();
        book.pending
            .retain(|old| !old.is(&sent.key, &sent.plugin_id, &sent.property));
        book.pending.push(sent.clone());
        drop(book);
        self.call(Call::Setting {
            key: sent.key,
            plugin_id: sent.plugin_id,
            property: sent.property,
            value: sent.value,
        });
    }

    /// A hot key of a plugin, as that of the stopwatch.
    pub(crate) fn shortcut(&self, plugin_id: &str, method: &str) {
        self.call(Call::Shortcut {
            plugin_id: plugin_id.to_owned(),
            method: method.to_owned(),
        });
    }
}
