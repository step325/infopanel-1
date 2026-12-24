//! The settings of the program. The panel devices are not modelled yet: their lists are
//! kept as they are.

mod document;
mod editor;
mod hardware;
mod hotkey;
mod interface;
mod schema;

use crate::document::FileFormat;
use crate::item::properties::Layout;
use crate::listed::Listed;
use crate::xml::XmlElement;

pub use document::{read_settings, write_settings};
pub use editor::EditorSettings;
pub use hardware::{MultiDeviceModes, SensorSettings, WebServerSettings};
pub use hotkey::{HotkeyBinding, Shortcut, StopwatchHotkeys};
pub use interface::InterfaceSettings;

/// The version a file without one has; the program then applies its migrations.
const OLDEST_VERSION: i32 = 114;

/// `settings.xml`.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    /// Main window and startup.
    pub ui: InterfaceSettings,
    /// Editor and autosave.
    pub editor: EditorSettings,
    /// LibreHardwareMonitor.
    pub sensors: SensorSettings,
    /// Whether each family of panels drives more than one device.
    pub multi_device: MultiDeviceModes,
    /// Hotkeys that switch the profile of a panel.
    pub hotkey_bindings: Vec<Listed<HotkeyBinding>>,
    /// Hotkeys of the bundled stopwatch. The program writes them but never loads them.
    pub stopwatch: StopwatchHotkeys,
    /// The web server.
    pub web_server: WebServerSettings,
    /// Frames per second of the overlays.
    pub target_frame_rate: i32,
    /// Milliseconds between two points of the graphs.
    pub target_graph_update_rate: i32,
    /// Version of the data folder, for migrations.
    pub version: i32,
    /// Profiles bound to a program appear with it.
    pub program_specific_panels_enabled: bool,
    /// And the others are then hidden.
    pub hide_other_profiles_when_program_specific_shown: bool,
    /// The elements of the file it came from.
    pub layout: Layout,
    /// How to write the file.
    pub format: FileFormat,
    /// The lists of devices, one for each family.
    devices: [Option<XmlElement>; schema::DEVICE_LISTS.len()],
}

impl Default for Settings {
    /// What the program starts from, written without byte order mark.
    fn default() -> Self {
        let mut format = FileFormat::default();
        format.bom = false;
        Self {
            ui: InterfaceSettings::default(),
            editor: EditorSettings::default(),
            sensors: SensorSettings::default(),
            multi_device: MultiDeviceModes::default(),
            hotkey_bindings: Vec::new(),
            stopwatch: StopwatchHotkeys::default(),
            web_server: WebServerSettings::default(),
            target_frame_rate: 15,
            target_graph_update_rate: 1000,
            version: OLDEST_VERSION,
            program_specific_panels_enabled: false,
            hide_other_profiles_when_program_specific_shown: true,
            layout: Layout::default(),
            format,
            devices: Default::default(),
        }
    }
}

impl Settings {
    /// What the program changes while loading: the autosave delay stays in 1 to 60.
    pub fn normalize(&mut self) {
        let delay = &mut self.editor.autosave_idle_seconds;
        *delay = (*delay).clamp(1, 60);
    }
}
