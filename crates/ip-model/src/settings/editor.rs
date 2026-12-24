//! Settings of the editor.

use crate::item::slot::Slot;

/// Selection, grid and autosave.
#[derive(Debug, Clone, PartialEq)]
pub struct EditorSettings {
    /// Color of the box around a selected item.
    pub selected_item_color: String,
    /// Draws the grid while items are selected.
    pub show_grid_lines: bool,
    /// Pixels between its lines.
    pub grid_lines_spacing: f32,
    /// Color of the lines.
    pub grid_lines_color: String,
    /// Keeps a copy of the profile being edited.
    pub autosave_enabled: bool,
    /// Seconds without changes before the copy is made.
    pub autosave_idle_seconds: i32,
}

impl Default for EditorSettings {
    fn default() -> Self {
        Self {
            selected_item_color: "#FF00FF00".to_owned(),
            show_grid_lines: true,
            grid_lines_spacing: 20.0,
            grid_lines_color: "#1A808080".to_owned(),
            autosave_enabled: false,
            autosave_idle_seconds: 3,
        }
    }
}

impl EditorSettings {
    /// The elements about selection and grid.
    pub(super) const LOOK: &'static [&'static str] = &[
        "SelectedItemColor",
        "ShowGridLines",
        "GridLinesSpacing",
        "GridLinesColor",
    ];

    /// Those about autosave, which .NET writes much further down.
    pub(super) const AUTOSAVE: &'static [&'static str] =
        &["AutosaveEnabled", "AutosaveIdleSeconds"];

    pub(super) fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        Some(match name {
            "SelectedItemColor" => Slot::Text(&mut self.selected_item_color),
            "ShowGridLines" => Slot::Bool(&mut self.show_grid_lines),
            "GridLinesSpacing" => Slot::Field(&mut self.grid_lines_spacing),
            "GridLinesColor" => Slot::Text(&mut self.grid_lines_color),
            "AutosaveEnabled" => Slot::Bool(&mut self.autosave_enabled),
            "AutosaveIdleSeconds" => Slot::Int(&mut self.autosave_idle_seconds),
            _ => return None,
        })
    }
}
