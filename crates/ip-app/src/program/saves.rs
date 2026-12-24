//! The settings and the list of profiles, saved after the last change, and what a change
//! of the settings does to the services (CFG-03, CFG-09).

use std::time::Instant;

use ip_editor::same_value;
use ip_model::Settings;
use ip_ui::{AppState, Change, Notice};

use super::engine::graph_interval;
use super::{Program, SOURCE};

const NOT_SAVED: &str = "Not saved";

impl Program {
    /// Logs and shows a failure with its own text, which says what to do about it.
    pub(super) fn failed(&mut self, state: &mut AppState, title: &str, why: &str) {
        self.log.error(SOURCE, &format!("{title}: {why}"));
        state.notify(Notice::error(title, why));
    }

    pub(super) fn heard_change(&mut self, state: &AppState, change: Change) {
        match change {
            Change::Settings => {
                self.settings_save.touch(Instant::now());
                self.apply_settings(&state.settings);
            }
            Change::Imported(profile) => self.imported.push(profile),
            Change::Profile(_) | Change::ProfileList | Change::Items(_) => {}
        }
        if !self.finished {
            self.sync(state);
        }
    }

    fn apply_settings(&mut self, settings: &Settings) {
        self.feed.rate.set(settings.target_frame_rate);
        self.history.set_interval(graph_interval(settings));
        if let Some(sources) = &mut self.sources {
            sources.apply(settings, &self.folder, &self.sensors, &self.log);
        }
        if self.owns_process {
            self.autostart(settings);
        }
    }

    /// Whether `settings` are worth writing: those made up for a damaged file are not
    /// until the user changes something, and the size of the window is not such a thing.
    pub(super) fn to_be_written(&self, settings: &Settings) -> bool {
        self.made_up.as_ref().is_none_or(|made_up| {
            let mut compared = settings.clone();
            compared.ui.ui_width = made_up.ui.ui_width;
            compared.ui.ui_height = made_up.ui.ui_height;
            !same_value(&compared, made_up)
        })
    }

    pub(super) fn save_settings(&mut self, state: &mut AppState) {
        if !self.to_be_written(&state.settings) {
            self.settings_save.saved();
            return;
        }
        match state.store.save_settings(&state.settings) {
            Ok(()) => {
                self.made_up = None;
                self.settings_save.saved();
            }
            Err(error) => {
                self.settings_save.failed(Instant::now());
                self.failed(state, NOT_SAVED, &format!("settings not saved: {error}"));
            }
        }
    }

    pub(super) fn save_profiles(&mut self, state: &mut AppState) {
        match state.store.save_profiles(&state.profiles) {
            Ok(()) => self.profiles_save.saved(),
            Err(error) => {
                self.profiles_save.failed(Instant::now());
                self.failed(state, NOT_SAVED, &format!("profiles not saved: {error}"));
            }
        }
    }

    pub(super) fn save_due(&mut self, state: &mut AppState, now: Instant) {
        if self.profiles_save.is_due(now) {
            self.save_profiles(state);
        }
        if self.settings_save.is_due(now) {
            self.save_settings(state);
        }
    }
}
