//! The two threads that do what is asked: one for the folders, one at a time so that
//! there are never two installs, and one for the calls to the hosts, which wait for an
//! answer.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};
use std::thread;

use ip_plugins::{ConfigValue, RegistryEntry, Release};

use super::shared::Shared;
use super::{install, start};

pub(super) enum Job {
    Start,
    Switch {
        key: String,
        on: bool,
    },
    Reload(String),
    Uninstall(String),
    Import(PathBuf),
    Install {
        entry: Box<RegistryEntry>,
        release: Box<Release>,
        replace: Option<String>,
    },
    /// Start again what a suspend stopped.
    Resume,
}

pub(super) enum Call {
    Action {
        key: String,
        plugin_id: String,
        method: String,
    },
    Setting {
        key: String,
        plugin_id: String,
        property: String,
        value: ConfigValue,
    },
    /// A button pressed by a hot key, which knows the plugin only.
    Shortcut { plugin_id: String, method: String },
}

fn done(shared: &Shared, job: Job) {
    match job {
        Job::Start => start::run(shared),
        Job::Switch { key, on } => shared.switch(&key, on),
        Job::Reload(key) => shared.reload(&key),
        Job::Uninstall(key) => install::uninstall(shared, &key),
        Job::Import(zip) => install::import(shared, &zip),
        Job::Install {
            entry,
            release,
            replace,
        } => install::install(shared, *entry, *release, replace.as_deref()),
        Job::Resume => shared.resume(),
    }
}

fn answered(shared: &Shared, call: Call) {
    let Ok(manager) = &shared.manager else {
        return;
    };
    match call {
        Call::Action {
            key,
            plugin_id,
            method,
        } => {
            if let Err(error) = manager.invoke_action(&key, &plugin_id, &method) {
                shared.tell.error("Action not done", &error.to_string());
            }
        }
        Call::Setting {
            key,
            plugin_id,
            property,
            value,
        } => {
            let applied = manager.apply_setting(&key, &plugin_id, &property, &value);
            let mut book = shared.book();
            book.pending
                .retain(|sent| !(sent.is(&key, &plugin_id, &property) && sent.value == value));
            drop(book);
            if let Err(error) = applied {
                shared.tell.error("Setting not changed", &error.to_string());
            }
        }
        Call::Shortcut { plugin_id, method } => {
            if let Err(error) = manager.invoke_hotkey(&plugin_id, &method) {
                shared.tell.warning(&format!("hot key: {error}"));
            }
        }
    }
    shared.tell.changed();
}

/// A thread that does in order what is sent to it, until the sender is gone.
fn worker<T: Send + 'static>(name: &str, shared: &Arc<Shared>, work: fn(&Shared, T)) -> Sender<T> {
    let (send, asked) = channel();
    let shared = shared.clone();
    let tell = shared.tell.clone();
    let run = move || asked.into_iter().for_each(|one| work(&shared, one));
    if let Err(error) = thread::Builder::new().name(name.to_owned()).spawn(run) {
        tell.error("Plugins", &error.to_string());
    }
    send
}

pub(super) fn files(shared: &Arc<Shared>) -> Sender<Job> {
    worker("plugin-files", shared, done)
}

pub(super) fn calls(shared: &Arc<Shared>) -> Sender<Call> {
    worker("plugin-calls", shared, answered)
}
