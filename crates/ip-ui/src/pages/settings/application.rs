//! Theme, scale, startup, autosave and the window.

use eframe::egui::Ui;
use ip_model::Settings;

use crate::number::{Rule, Target, field};
use crate::text::settings as text;
use crate::widgets::{choice, help, section, switch};

/// `SettingsViewModel.cs:25-31`.
const SCALES: [f32; 5] = [0.8, 0.9, 1.0, 1.1, 1.2];

fn theme(ui: &mut Ui, settings: &mut Settings) {
    // Anything but 1 is shown as light, and is written back only if chosen.
    let mut dark = settings.ui.app_theme == 1;
    let name = |dark: bool| if dark { text::DARK } else { text::LIGHT }.to_owned();
    let before = dark;
    let options = [(false, name(false)), (true, name(true))];
    choice(ui, text::THEME, &mut dark, name(before), options);
    if dark != before {
        settings.ui.app_theme = i32::from(dark);
    }
    help(ui, text::THEME_HELP);
}

fn startup(ui: &mut Ui, settings: &mut Settings) {
    let window = &mut settings.ui;
    switch(
        ui,
        &mut window.auto_start,
        text::AUTO_START,
        text::AUTO_START_HELP,
    );
    if window.auto_start {
        let delay = Target::Settings(|settings, v| settings.ui.auto_start_delay = v as i32);
        let rule = Rule::whole(0, i32::MAX).large(5.0);
        field(
            ui,
            text::START_DELAY,
            rule,
            window.auto_start_delay.into(),
            delay,
        );
    }
    let editor = &mut settings.editor;
    switch(
        ui,
        &mut editor.autosave_enabled,
        text::AUTOSAVE,
        text::AUTOSAVE_HELP,
    );
    if editor.autosave_enabled {
        let seconds = editor.autosave_idle_seconds;
        let after = Target::Settings(|settings, v| {
            settings.editor.autosave_idle_seconds = v as i32;
        });
        let rule = Rule::whole(1, 60);
        field(ui, text::AUTOSAVE_AFTER, rule, seconds.into(), after);
    }
}

pub(crate) fn show(ui: &mut Ui, settings: &mut Settings) {
    section(ui, text::APPLICATION);
    theme(ui, settings);
    let scale = &mut settings.ui.ui_scale;
    let options = SCALES.map(|value| (value, text::scale(value)));
    let shown = text::scale(*scale);
    choice(ui, text::UI_SCALE, scale, shown, options);
    help(ui, text::UI_SCALE_HELP);
    startup(ui, settings);
    let window = &mut settings.ui;
    switch(
        ui,
        &mut window.minimize_to_tray,
        text::MINIMIZE_TO_TRAY,
        text::MINIMIZE_TO_TRAY_HELP,
    );
    switch(
        ui,
        &mut window.start_minimized,
        text::START_MINIMIZED,
        text::START_MINIMIZED_HELP,
    );
    switch(
        ui,
        &mut window.close_to_minimize,
        text::CLOSE_TO_MINIMIZE,
        text::CLOSE_TO_MINIMIZE_HELP,
    );
}
