//! What the plugin threads share: the hosts, the folders and what is known of them.

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ip_plugins::{Catalog, DisabledPlugins, HostManager, PluginPackage, discover_plugins};
use ip_store::Store;

use super::book::Book;
use super::news::Tell;
use super::places::Places;

/// For a host to leave before its files are replaced or removed.
pub(super) const LEAVING: Duration = Duration::from_secs(10);

pub(super) struct Shared {
    /// `None` when there is nothing that runs the hosts, and then why.
    pub(super) manager: Result<HostManager, String>,
    pub(super) book: Mutex<Book>,
    /// Set for good or for a suspend: no host is started while it is.
    pub(super) closing: Mutex<bool>,
    pub(super) places: Places,
    pub(super) store: Store,
    pub(super) catalog: Catalog,
    pub(super) tell: Tell,
}

pub(super) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Shared {
    pub(super) fn book(&self) -> MutexGuard<'_, Book> {
        lock(&self.book)
    }

    pub(super) fn package(&self, key: &str) -> Option<PluginPackage> {
        self.book().package(key).cloned()
    }

    /// Reads which plugins are off; without the file, none is.
    pub(super) fn read_states(&self) {
        match self.store.load_plugin_states() {
            Ok(bytes) => self.book().off = DisabledPlugins::parse(&bytes),
            Err(error) => self
                .tell
                .error("Plugin settings not read", &error.to_string()),
        }
    }

    /// Changes which plugins are off and writes `plugins.bin`.
    pub(super) fn save_state(&self, key: &str, enabled: bool) {
        let bytes = {
            let mut book = self.book();
            book.off.set_enabled(key, enabled);
            book.off.to_bytes()
        };
        if let Err(error) = self.store.save_plugin_states(&bytes) {
            self.tell
                .error("Plugin settings not saved", &error.to_string());
        }
    }

    /// Registers the host of a folder, or leaves why it has none.
    fn register(&self, package: &PluginPackage) {
        let key = package.state_key.clone();
        let judged = match &self.manager {
            Ok(manager) => self.places.may_run(&package.dll_path).map(|()| manager),
            Err(why) => Err(why.clone()),
        };
        let manager = match judged {
            Ok(manager) => manager,
            Err(why) => {
                self.tell.warning(&format!("{key} is not loaded: {why}"));
                self.book().refused.insert(key, why);
                return;
            }
        };
        let closing = lock(&self.closing);
        if *closing {
            return;
        }
        let enabled = self.book().off.is_enabled(&key);
        if let Err(error) = manager.add(package.host_spec(), enabled) {
            self.tell.error("Plugin not started", &error.to_string());
        }
    }

    /// Searches the folders again and registers what has no host yet.
    pub(super) fn refresh(&self) {
        let found = discover_plugins(&self.places.folders());
        for problem in &found.problems {
            let said = format!("{}: {}", problem.path.display(), problem.error);
            self.tell.warning(&said);
        }
        let new: Vec<PluginPackage> = {
            let mut book = self.book();
            book.packages = found.packages;
            book.refused.clear();
            book.packages.clone()
        };
        for package in &new {
            let key = &package.state_key;
            let known = self
                .manager
                .as_ref()
                .is_ok_and(|manager| manager.state(key).is_some());
            if !known {
                self.register(package);
            }
        }
        self.tell.changed();
    }

    /// Stops the host of a folder and forgets it, so that its files can be changed.
    pub(super) fn leave(&self, key: &str) -> Result<(), String> {
        let Ok(manager) = &self.manager else {
            return Ok(());
        };
        if manager.state(key).is_none() {
            return Ok(());
        }
        let ending = manager.remove(key).map_err(|error| error.to_string())?;
        if ending.wait(LEAVING) {
            return Ok(());
        }
        Err("its host is still running".to_owned())
    }

    /// What the user asked of a switch, already shown by the page.
    pub(super) fn switch(&self, key: &str, on: bool) {
        self.save_state(key, on);
        let done = match &self.manager {
            Ok(manager) if manager.state(key).is_some() => manager.set_enabled(key, on),
            _ => {
                // Refused before: it may pass now.
                if let Some(package) = self.package(key).filter(|_| on) {
                    self.book().refused.remove(key);
                    self.register(&package);
                }
                Ok(())
            }
        };
        if let Err(error) = done {
            self.tell.error("Plugin not switched", &error.to_string());
        }
        self.tell.changed();
    }

    pub(super) fn reload(&self, key: &str) {
        let known = self
            .manager
            .as_ref()
            .ok()
            .filter(|manager| manager.state(key).is_some());
        if let Some(manager) = known {
            let closing = lock(&self.closing);
            if !*closing && let Err(error) = manager.reload(key) {
                self.tell.error("Plugin not reloaded", &error.to_string());
            }
        } else if let Some(package) = self.package(key) {
            self.book().refused.remove(key);
            self.register(&package);
        }
        self.tell.changed();
    }

    /// Starts again the hosts a suspend stopped, those that are on.
    pub(super) fn resume(&self) {
        let mut closing = lock(&self.closing);
        *closing = false;
        let Ok(manager) = &self.manager else {
            return;
        };
        let keys: Vec<String> = {
            let book = self.book();
            let on = book.packages.iter().map(|package| &package.state_key);
            on.filter(|key| book.off.is_enabled(key)).cloned().collect()
        };
        for key in keys.iter().filter(|key| manager.state(key).is_some()) {
            if let Err(error) = manager.reload(key) {
                self.tell.error("Plugin not started", &error.to_string());
            }
        }
        drop(closing);
        self.tell.changed();
    }
}
