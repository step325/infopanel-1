//! The USB panels beside the rest of the program: run as the settings ask, shown
//! in their page and searched from it.

use std::time::{Duration, Instant};

use ip_model::{Listed, ThermalrightPanelModel};
use ip_ui::{AppState, PanelFamily, PanelModelInfo};

use super::{Program, SOURCE};
use crate::panels::{Found, SUSPEND_LIMIT, entries, model_info};

/// The state of the panels changes this often at most in the page (CFG-17).
const TOLD_EVERY: Duration = Duration::from_secs(1);

impl Program {
    /// Starts and stops the panels and puts in the page what they say.
    pub(super) fn run_panels(&mut self, state: &mut AppState, now: Instant) {
        let known = state.known_profiles().map(|profile| profile.guid);
        let known = known.collect();
        let changed = self.panels.supervise(entries(&state.settings, &known));
        let due = self
            .panels_told
            .is_none_or(|told| now.duration_since(told) >= TOLD_EVERY);
        if changed || due {
            self.panels_told = Some(now);
            state.panels.status = self.panels.statuses();
            self.save_learnt(state, now);
        }
    }

    /// The model a panel answered with takes the place of the one saved.
    fn save_learnt(&mut self, state: &mut AppState, now: Instant) {
        for (key, model) in self.panels.learnt() {
            let saved = ThermalrightPanelModel::from_xml(model.enum_name);
            let devices = state.settings.devices.thermalright.iter_mut();
            let mut known = devices.filter_map(|listed| match listed {
                Listed::Known(device) => Some(device),
                Listed::Opaque(_) => None,
            });
            let found = known.find(|device| {
                device.base.device_id == key.device_id
                    && device.base.device_location == key.location
            });
            let Some(device) = found.filter(|device| device.model != saved) else {
                continue;
            };
            device.model = saved;
            self.panels.adopt(&key, model);
            self.settings_save.touch(now);
        }
    }

    pub(super) fn searched(
        &mut self,
        state: &mut AppState,
        family: PanelFamily,
        found: Result<Found, String>,
    ) {
        match found {
            Ok(found) => {
                for driver in found.warnings {
                    state.wrong_panel_driver(&driver);
                }
                state.found_panels(family, found.panels);
                for why in found.failures {
                    self.search_failed(state, family, &why);
                }
            }
            Err(why) => self.search_failed(state, family, &why),
        }
    }

    fn search_failed(&self, state: &mut AppState, family: PanelFamily, why: &str) {
        let said = format!("search of {family:?} panels: {why}");
        self.log.warning(SOURCE, &said);
        state.discovery_failed(family, why);
    }

    /// The saved model, with what the panel itself has said.
    pub(super) fn panel_shown(
        &self,
        family: PanelFamily,
        device_id: &str,
        model: &str,
    ) -> Option<PanelModelInfo> {
        let mut info = model_info(family, model, self.panels.flicker_fix(device_id))?;
        let says_size = matches!(
            family,
            PanelFamily::Jl | PanelFamily::Jonsbo | PanelFamily::Vmax
        );
        if let Some((name, size)) = self.panels.said(device_id).filter(|_| says_size) {
            (info.width, info.height) = size;
            if let Some(name) = name.filter(|_| family == PanelFamily::Jonsbo) {
                info.name = format!("{} {name}", info.name);
            }
        }
        Some(info)
    }

    /// Stops every panel and waits a short while; none starts until
    /// [`resume_panels`](Program::resume_panels). The suspend of the system does the
    /// same from its own thread, which does not wait for the interface.
    pub fn suspend_panels(&mut self) {
        self.panels.suspend_within(SUSPEND_LIMIT);
    }

    /// Lets the panels start again, at the next round.
    pub fn resume_panels(&mut self) {
        self.panels.resume();
    }
}
