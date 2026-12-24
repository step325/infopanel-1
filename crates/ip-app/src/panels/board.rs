//! What the running panels say of themselves, written by their threads and read
//! by the program.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ip_ui::PanelStatus;

use super::told::Facts;
use super::wanted::Identity;

/// What is known of one panel.
#[derive(Debug, Clone, Default)]
pub(super) struct Report {
    pub(super) status: PanelStatus,
    pub(super) facts: Facts,
    /// Size of its pictures, once it has been open.
    pub(super) size: Option<(u32, u32)>,
}

/// Shared by the program and the threads of the panels; clones share it.
#[derive(Debug, Clone, Default)]
pub(super) struct Board(Arc<Mutex<HashMap<Identity, Report>>>);

impl Board {
    fn reports(&self) -> MutexGuard<'_, HashMap<Identity, Report>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn update(&self, panel: &Identity, change: impl FnOnce(&mut Report)) {
        change(self.reports().entry(panel.clone()).or_default());
    }

    pub(super) fn get(&self, panel: &Identity) -> Option<Report> {
        self.reports().get(panel).cloned()
    }

    pub(super) fn forget(&self, panel: &Identity) {
        self.reports().remove(panel);
    }
}
