//! The global hotkeys (`UsbPanelsPage.xaml:2357-2504`, `PluginProperties.xaml:367-450`).

pub(crate) const HEADING: &str = "Global Hotkeys";
pub(crate) const SUBTITLE: &str = "Switch panel profiles with keyboard shortcuts";
pub(crate) const SYSTEM_WIDE: &str = "Global hotkeys are system-wide and will override the same \
     shortcut in other applications. Use multi-modifier combos to avoid conflicts (e.g. \
     Ctrl+Alt+1).";
pub(crate) const HOTKEY: &str = "Hotkey";
pub(crate) const PANEL: &str = "Panel";
pub(crate) const PROFILE: &str = "Profile";
pub(crate) const ADD: &str = "Add";
pub(crate) const SAVE: &str = "Save";
pub(crate) const CANCEL: &str = "Cancel";
pub(crate) const EDIT: &str = "Edit Hotkey";
pub(crate) const REMOVE: &str = "Remove Hotkey";
pub(crate) const EMPTY: &str = "Click and press a key combo";
pub(crate) const WAITING: &str = "Press a key combo...";
pub(crate) const KEYPAD_GUESSED: &str = "The numeric keypad is taken as the main keyboard.";
pub(crate) const NOT_SET: &str = "(not set)";
pub(crate) const NOT_REGISTERED: &str = "(not registered)";
pub(crate) const ERROR: &str = "Error";
pub(crate) const WARNING: &str = "Warning";
pub(crate) const CAPTURE_FIRST: &str = "Please capture a hotkey first.";
pub(crate) const NEEDS_MODIFIER: &str =
    "At least one modifier key (Ctrl, Alt, Shift, Win) is required.";
pub(crate) const SELECT_PANEL: &str = "Please select a panel.";
pub(crate) const SELECT_PROFILE: &str = "Please select a profile.";
pub(crate) const DUPLICATE: &str = "This key combo is already assigned to another hotkey.";

pub(crate) const STOPWATCH_HEADING: &str = "Global hotkeys";
pub(crate) const STOPWATCH_HELP: &str = "Shortcuts work while InfoPanel is running. Each chord \
     needs at least one modifier (Ctrl, Alt, Shift, Win).";
pub(crate) const STOPWATCH_INFO: &str = "Maps to Start, Stop, and Reset. Turn on the plugin \
     switch in the header if hotkeys have no effect.";
pub(crate) const STOPWATCH_EMPTY: &str = "Click and press a key combo (optional)";
pub(crate) const CLEAR: &str = "Clear";
pub(crate) const START: &str = "Start";
pub(crate) const STOP: &str = "Stop";
pub(crate) const RESET: &str = "Reset";

pub(crate) fn not_registered(chord: &str) -> String {
    format!(
        "Hotkey {chord} was saved but could not be registered. It may be in use by another \
         application."
    )
}

pub(crate) fn switches(panel: &str, profile: &str) -> String {
    format!("Switch {panel} to profile {profile}")
}
