//! The switches of the plugins page. At the end of the program no host is started by
//! them.

use super::shared::{Shared, lock};

impl Shared {
    /// What the user asked of a switch, already shown by the page.
    pub(super) fn switch(&self, key: &str, on: bool) {
        self.save_state(key, on);
        let done = match &self.manager {
            Ok(manager) if manager.state(key).is_some() => {
                let closing = lock(&self.closing);
                // At the end of the program only the choice is kept.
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
}
