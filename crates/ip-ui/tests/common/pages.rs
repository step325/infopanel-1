//! The pages two test files start from.

use ip_model::{Profile, Settings};
use ip_ui::{AppState, Page};

use super::{Fake, TempDir, Ui, click, guid, on_page, state};

/// The profiles page with the properties of the first profile, named `One`, open.
pub fn detail(state: AppState, backend: Fake) -> Ui {
    let mut ui = on_page(state, Page::Profiles, backend);
    click(&mut ui, "One");
    ui
}

/// The profile the tests edit.
pub fn first(ui: &Ui) -> &Profile {
    ui.state().state().profile(&guid(1)).unwrap()
}

/// The settings page over one profile.
pub fn settings_page(dir: &TempDir, backend: Fake) -> Ui {
    on_page(state(dir, &["One"]), Page::Settings, backend)
}

pub fn settings(ui: &Ui) -> &Settings {
    &ui.state().state().settings
}
