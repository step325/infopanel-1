//! The profiles page.

pub(crate) const HEADING: &str = "Profiles";
pub(crate) const IMPORT: &str = "Import Profile";
pub(crate) const NEW: &str = "New Profile";
pub(crate) const ACTIVE: &str = "Active";
pub(crate) const EXPORT: &str = "Export";
pub(crate) const DUPLICATE: &str = "Duplicate";
pub(crate) const DELETE: &str = "Delete";
pub(crate) const CLOSE: &str = "Close Panel";
pub(crate) const COPY_SUFFIX: &str = " Copy";

pub(crate) const GUIDE: &str = "Select a profile to change its size, its position, the \
    monitor it is shown on and its default colors and font. Use New Profile to start an \
    empty one, or Import Profile to bring in an .infopanel file.";

pub(crate) const GENERAL: &str = "General";
pub(crate) const NAME: &str = "Name";
pub(crate) const DISPLAY: &str = "Display";
pub(crate) const DISPLAY_HINT: &str = "Display this panel is assigned to";
pub(crate) const NOT_CONNECTED: &str = "(not connected)";
pub(crate) const STRICT: &str = "Strict window matching";
pub(crate) const STRICT_HINT: &str = "Enforce strict window matching. Panel will not move \
    over to a visible window even if the target display monitor is off.";
pub(crate) const TOPMOST: &str = "Topmost";
pub(crate) const TOPMOST_HINT: &str = "Keep panel visible on top of all other windows.";
pub(crate) const DRAG: &str = "Drag";
pub(crate) const DRAG_HINT: &str = "Enables drag and drop placement of panel.";
pub(crate) const RESIZE: &str = "Resize";
pub(crate) const RESIZE_HINT: &str = "Enables drag resizing of panel.";
pub(crate) const TRIGGERS: &str = "Trigger apps";
pub(crate) const TRIGGERS_HELP: &str = "Trigger app(s) — show this panel only when this \
    process is in foreground (e.g. game.exe). Comma-separated.";
pub(crate) const TRIGGERS_HINT: &str = "Process name(s), e.g. Cyberpunk2077, chrome";
pub(crate) const SELECT_PROCESS: &str = "Select from list...";
pub(crate) const WIDTH: &str = "Width";
pub(crate) const HEIGHT: &str = "Height";
pub(crate) const FILL_SCREEN: &str = "Fill screen";
pub(crate) const X: &str = "X";
pub(crate) const Y: &str = "Y";
pub(crate) const RESET_POSITION: &str = "Reset window position";

pub(crate) const APPEARANCE: &str = "Appearance";
pub(crate) const BACKGROUND: &str = "Background Color";
pub(crate) const TEXT_COLOR: &str = "Default Text Color";
pub(crate) const FONT: &str = "Default Font Family";
pub(crate) const FONT_SIZE: &str = "Default Font Size";
pub(crate) const FONT_SCALE: &str = "Global Font Scale";
pub(crate) const RENDERING: &str = "Rendering";
pub(crate) const OPEN_GL: &str = "Use OpenGL (GPU) rendering";
/// The mode is put off in this rewrite (`PIANO.md`).
pub(crate) const OPEN_GL_OFF: &str =
    "OpenGL drawing is not available yet: the profile is drawn by the processor.";
pub(crate) const SHOW_FPS: &str = "Show Panel Overlay";
pub(crate) const SAVE: &str = "Save";
pub(crate) const REVERT: &str = "Revert";

pub(crate) const PICKER_TITLE: &str = "Select running program";
pub(crate) const PICKER_HINT: &str = "Select a running process to use as the trigger app.";
pub(crate) const FILTER: &str = "Filter...";

pub(crate) const DELETE_TITLE: &str = "Confirm Deletion";
pub(crate) const DELETE_MESSAGE: &str =
    "This will permanently delete the profile and all associated items.";

pub(crate) const SAVED: &str = "Profile Saved";
pub(crate) const IMPORTED: &str = "Profile Imported";
pub(crate) const IMPORT_FAILED: &str = "Profile Not Imported";
pub(crate) const EXPORTED: &str = "Profile Exported";
pub(crate) const EXPORT_FAILED: &str = "Profile Not Exported";
pub(crate) const CANNOT_DELETE: &str = "Cannot Delete Profile";
pub(crate) const NOT_REVERTED: &str = "Nothing to revert to";
pub(crate) const NOT_REVERTED_MESSAGE: &str = "The profile has never been saved.";
pub(crate) const TRIGGER_TITLE: &str = "Trigger app";

pub(crate) fn new_name(number: usize) -> String {
    format!("Profile {number}")
}

pub(crate) fn added_trigger(process: &str, profile: &str) -> String {
    format!("Added '{process}' to {profile}.")
}

pub(crate) fn preview_of(profile: &str) -> String {
    format!("Preview of {profile}")
}

pub(crate) fn app_line(triggers: &str) -> String {
    format!("App: {triggers}")
}
