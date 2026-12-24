//! The look of the editor on the panels, and the profiles bound to a program.

use eframe::egui::Ui;
use ip_model::Settings;

use crate::number::{Rule, Target, field};
use crate::text::settings as text;
use crate::widgets::{color_field, help, section, switch};

fn editor(ui: &mut Ui, settings: &mut Settings) {
    let editor = &mut settings.editor;
    color_field(ui, text::SELECTED_COLOR, &mut editor.selected_item_color);
    help(ui, text::SELECTED_COLOR_HELP);
    switch(ui, &mut editor.show_grid_lines, text::GRID, text::GRID_HELP);
    if editor.show_grid_lines {
        color_field(ui, text::GRID_COLOR, &mut editor.grid_lines_color);
        let spacing = editor.grid_lines_spacing;
        let target = Target::Settings(|settings, v| {
            settings.editor.grid_lines_spacing = v as f32;
        });
        let rule = Rule::new(5.0, f64::from(f32::MAX)).step(5.0);
        field(ui, text::GRID_SPACING, rule, spacing.into(), target);
    }
}

pub(crate) fn show(ui: &mut Ui, settings: &mut Settings) {
    section(ui, text::PANEL);
    editor(ui, settings);
    section(ui, text::AUTOMATION);
    switch(
        ui,
        &mut settings.program_specific_panels_enabled,
        text::PROGRAM_PANELS,
        text::PROGRAM_PANELS_HELP,
    );
    if settings.program_specific_panels_enabled {
        switch(
            ui,
            &mut settings.hide_other_profiles_when_program_specific_shown,
            text::HIDE_OTHERS,
            text::HIDE_OTHERS_HELP,
        );
    }
}
