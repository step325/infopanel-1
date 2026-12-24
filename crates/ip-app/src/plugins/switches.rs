//! The switches of the plugins page and the resume after a suspend, during which no
//! host is started.

use ip_plugins::PluginPackage;

use super::shared::{Shared, lock};

impl Shared {
    /// What the user asked of a switch, already shown by the page.
    pub(super) fn switch(&self, key: &str, on: bool) {
        self.save_state(key, on);
        let done = match &self.manager {
            Ok(manager) if manager.state(key).is_some() => {
                let closing = lock(&self.closing);
                // While suspended only the choice is kept: the resume follows it.
                match *closing {
                    true => Ok(()),
                    false => manager.set_enabled(key, on),
                }
            }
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

    /// Starts again the hosts a suspend stopped, those that are on, and registers the
    /// folders installed meanwhile.
    pub(super) fn resume(&self) {
        let mut closing = lock(&self.closing);
        *closing = false;
        let Ok(manager) = &self.manager else {
            return;
        };
        let (known, new): (Vec<PluginPackage>, Vec<PluginPackage>) = {
            let book = self.book();
            let all = book.packages.iter().cloned();
            all.filter(|package| !book.refused.contains_key(&package.state_key))
                .partition(|package| manager.state(&package.state_key).is_some())
        };
        for package in &known {
            let key = &package.state_key;
            if self.book().off.is_enabled(key)
                && let Err(error) = manager.reload(key)
            {
                self.tell.error("Plugin not started", &error.to_string());
            }
        }
        // `register` takes this lock itself.
        drop(closing);
        new.iter().for_each(|package| self.register(package));
        self.tell.changed();
    }
}
