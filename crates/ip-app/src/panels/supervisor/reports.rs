//! What the program reads of its panels.

use std::collections::HashMap;

use ip_panels::thermalright::ThermalrightModel;
use ip_ui::{PanelKey, PanelStatus};

use super::Panels;
use crate::panels::board::Report;
use crate::panels::spec::Spec;

impl Panels {
    /// Of the entries whose panel runs or is refused, by the names the page
    /// gives them.
    fn reports(&self) -> impl Iterator<Item = (&PanelKey, Report)> {
        self.wanted.iter().filter_map(|entry| {
            let identity = &entry.identity;
            let told = self.running.contains_key(identity) || self.refused.contains(identity);
            let report = told.then(|| self.board.get(identity)).flatten()?;
            Some((&entry.key, report))
        })
    }

    /// The state of each panel, for the page.
    pub(crate) fn statuses(&self) -> HashMap<PanelKey, PanelStatus> {
        let reports = self.reports();
        reports
            .map(|(key, report)| (key.clone(), report.status))
            .collect()
    }

    /// The models that answering panels have said, to be saved in place of
    /// `Unknown` (`TDT:781`).
    pub(crate) fn learnt(&self) -> Vec<(PanelKey, &'static ThermalrightModel)> {
        let reports = self.reports();
        reports
            .filter_map(|(key, report)| Some((key.clone(), report.facts.learnt?)))
            .collect()
    }

    /// The name a panel gives itself and the size of its pictures, if it has
    /// been open.
    pub(crate) fn said(&self, device_id: &str) -> Option<(Option<String>, (u32, u32))> {
        let mut reports = self.reports();
        let (_, report) = reports.find(|(key, _)| key.device_id == device_id)?;
        Some((report.facts.name, report.size?))
    }

    /// Whether the Flicker Fix of a saved panel is on.
    pub(crate) fn flicker_fix(&self, device_id: &str) -> bool {
        let mut saved = self.wanted.iter();
        saved.any(|entry| entry.key.device_id == device_id && entry.live.flicker_fix)
    }

    /// The model of `key` has been saved as the panel said it: its driver knows
    /// it already and goes on.
    pub(crate) fn adopt(&mut self, key: &PanelKey, model: &'static ThermalrightModel) {
        let entry = self.wanted.iter().find(|entry| entry.key == *key);
        let running = entry.and_then(|entry| self.running.get_mut(&entry.identity));
        if let Some(Spec::Thermalright { model: saved, .. }) =
            running.map(|running| &mut running.spec)
        {
            *saved = Some(model);
        }
    }
}
