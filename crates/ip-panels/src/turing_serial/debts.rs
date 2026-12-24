//! What the panels are still owed of messages cut short, by saved panel. It
//! outlives the drivers: a stop is what ends one, and is also what may cut a
//! picture. Kept in memory only, so a restart of the program forgets it, and a
//! panel unplugged while no driver looks for it is still held to its debt.

use std::collections::HashMap;
use std::sync::atomic::AtomicUsize;
use std::sync::{Arc, Mutex, PoisonError};

use super::TuringSerialModel;
use super::discovery::names_a_panel;

/// Model of a saved panel and what tells it from the others of that model.
type Saved = (TuringSerialModel, String);

/// The debts of the serial panels. The application makes one and gives a clone
/// of it to every [`super::SerialLinks`].
#[derive(Debug, Clone, Default)]
pub struct SerialDebts {
    panels: Arc<Mutex<HashMap<Saved, Arc<AtomicUsize>>>>,
}

impl SerialDebts {
    /// The bytes owed to one saved panel, known by its identifier if that names
    /// one, else by its port.
    pub(super) fn of(
        &self,
        model: TuringSerialModel,
        saved_id: &str,
        saved_port: &str,
    ) -> Arc<AtomicUsize> {
        let panel = match names_a_panel(saved_id) {
            true => saved_id.to_ascii_uppercase(),
            false => saved_port.to_owned(),
        };
        let mut panels = self.panels.lock().unwrap_or_else(PoisonError::into_inner);
        panels.entry((model, panel)).or_default().clone()
    }
}
