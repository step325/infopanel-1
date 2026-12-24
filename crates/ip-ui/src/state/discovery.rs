//! The answers of the searches of panels.

use ip_model::{Guid, Listed, PanelDevice};

use super::{AppState, FoundPanel, Notice, PanelChoice, PanelFamily};
use crate::Change;
use crate::panels::family::{Family, with_family};
use crate::panels::merge::merge;
use crate::text::panels as text;

impl AppState {
    /// The panels a search of a family found: the new ones are added with the first
    /// profile, the known ones take their new place.
    pub fn found_panels(&mut self, family: PanelFamily, found: Vec<FoundPanel>) {
        self.panels.searching.remove(&family);
        self.panels.choices.retain(|choice| choice.family != family);
        if family == PanelFamily::Thermalright {
            for issue in found.iter().filter_map(|panel| panel.driver_issue.as_ref()) {
                self.wrong_panel_driver(issue);
            }
        }
        with_family!(family, M => self.merge_panels::<M>(found));
    }

    /// A Thermalright panel whose Windows driver is not the one that reaches it.
    pub fn wrong_panel_driver(&mut self, driver: &str) {
        let message = text::wrong_driver(driver);
        self.notify(Notice::error(text::WRONG_DRIVER, message));
    }

    /// A search could not be done.
    pub fn discovery_failed(&mut self, family: PanelFamily, reason: &str) {
        self.panels.searching.remove(&family);
        self.notify(Notice::error(text::SEARCH_FAILED, reason));
    }

    /// Asks for a search, unless one of the family is running.
    pub(crate) fn search_panels(&mut self, family: PanelFamily) {
        if self.panels.searching.insert(family) {
            self.ask(crate::Request::Discover(family));
        }
    }

    fn merge_panels<M: Family>(&mut self, found: Vec<FoundPanel>) {
        let first = self.known_profiles().next();
        let profile = first.map_or_else(Guid::default, |profile| profile.guid);
        let devices = M::devices(&mut self.settings.devices);
        let before = devices.clone();
        let choices = merge(devices, found, profile);
        let changed = *devices != before;
        self.panels.choices.extend(choices);
        if changed {
            self.record(Change::Settings);
        }
    }

    /// The user says that the saved entry of a choice drives this candidate; the other
    /// candidates are then added as new ones.
    pub(crate) fn choose_panel(&mut self, choice: usize, candidate: usize) {
        if choice >= self.panels.choices.len() {
            return;
        }
        let mut choice = self.panels.choices.remove(choice);
        if candidate >= choice.candidates.len() {
            return;
        }
        let chosen = choice.candidates.remove(candidate);
        with_family!(choice.family, M => self.give_panel::<M>(choice, chosen));
    }

    /// A question whose entry is gone has nothing to choose: what the search found for
    /// it is added as new panels.
    pub(crate) fn settle_choices<M: Family>(&mut self) {
        let devices = M::devices(&mut self.settings.devices);
        let saved = |choice: &PanelChoice| {
            devices.iter().filter_map(Listed::known).any(|device| {
                device.base.device_id == choice.saved_id
                    && device.base.device_location == choice.saved_location
            })
        };
        let choices = std::mem::take(&mut self.panels.choices).into_iter();
        let (kept, gone): (Vec<_>, Vec<_>) =
            choices.partition(|choice| choice.family != M::FAMILY || saved(choice));
        self.panels.choices = kept;
        let found: Vec<_> = gone.into_iter().flat_map(|c| c.candidates).collect();
        if !found.is_empty() {
            self.merge_panels::<M>(found);
        }
    }

    /// Nothing is done if the entry was removed meanwhile.
    fn give_panel<M: Family>(&mut self, choice: PanelChoice, chosen: FoundPanel) {
        let devices = M::devices(&mut self.settings.devices).iter_mut();
        let saved = devices.filter_map(|listed| match listed {
            Listed::Known(device) => Some(device),
            Listed::Opaque(_) => None,
        });
        let named = |device: &&mut PanelDevice<M>| {
            device.base.device_id == choice.saved_id
                && device.base.device_location == choice.saved_location
        };
        let Some(device) = saved.into_iter().find(named) else {
            return;
        };
        device.base.device_id = chosen.device_id;
        device.base.device_location = chosen.location;
        self.record(Change::Settings);
        self.merge_panels::<M>(choice.candidates);
    }
}
