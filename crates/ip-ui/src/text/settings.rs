//! The settings page.

pub(crate) const HEADING: &str = "Settings";

pub(crate) const APPLICATION: &str = "Application";
pub(crate) const THEME: &str = "App theme";
pub(crate) const THEME_HELP: &str = "Select which app theme to display";
pub(crate) const LIGHT: &str = "Light";
pub(crate) const DARK: &str = "Dark";
pub(crate) const UI_SCALE: &str = "UI Scale";
pub(crate) const UI_SCALE_HELP: &str = "Change InfoPanel UI scale to fit or zoom accordingly.";
pub(crate) const AUTO_START: &str = "Run on startup";
pub(crate) const AUTO_START_HELP: &str = "Launch InfoPanel automatically on windows sign in.";
pub(crate) const START_DELAY: &str = "Startup delay (secs):";
pub(crate) const AUTOSAVE: &str = "Autosave";
pub(crate) const AUTOSAVE_HELP: &str =
    "Periodically backs up unsaved changes and offers to restore them on next launch.";
pub(crate) const AUTOSAVE_AFTER: &str = "Autosave after (secs):";
pub(crate) const MINIMIZE_TO_TRAY: &str = "Minimize to tray";
pub(crate) const MINIMIZE_TO_TRAY_HELP: &str = "Minimize InfoPanel to the system tray instead.";
pub(crate) const START_MINIMIZED: &str = "Start minimised";
pub(crate) const START_MINIMIZED_HELP: &str = "Runs InfoPanel minimized on startup.";
pub(crate) const CLOSE_TO_MINIMIZE: &str = "Close to minimize";
pub(crate) const CLOSE_TO_MINIMIZE_HELP: &str =
    "Minimize InfoPanel instead of closing when the window close button is clicked.";

pub(crate) const PANEL: &str = "Panel";
pub(crate) const SELECTED_COLOR: &str = "Selected item color";
pub(crate) const SELECTED_COLOR_HELP: &str = "Select an item via the Design Page or middle \
    click on the panel itself when Design Page is active.";
pub(crate) const GRID: &str = "Show grid lines";
pub(crate) const GRID_HELP: &str = "Display grid lines when an item is selected.";
pub(crate) const GRID_COLOR: &str = "Grid lines color";
pub(crate) const GRID_SPACING: &str = "Grid spacing in px";

pub(crate) const AUTOMATION: &str = "Automation";
pub(crate) const PROGRAM_PANELS: &str = "Enable program-specific panels";
pub(crate) const PROGRAM_PANELS_HELP: &str =
    "Automatically show or hide panels based on the foreground application.";
pub(crate) const HIDE_OTHERS: &str = "Hide other profiles when program-specific panel is shown";
pub(crate) const HIDE_OTHERS_HELP: &str = "When a game or app triggers its panel, hide all \
    other panels to avoid overlap and save resources. Recommended: on.";

pub(crate) const LIBRE_SECTION: &str = "Libre";
pub(crate) const LIBRE: &str = "Enable LibreHardwareMonitor";
pub(crate) const LIBRE_HELP: &str = "Enables polling LibreHardwareMonitor sensor data.";
pub(crate) const EXTERNAL_LIBRE: &str = "Read an external LibreHardwareMonitor";
pub(crate) const EXTERNAL_LIBRE_HELP: &str = "Read the sensors of a LibreHardwareMonitor \
    that is already open, through its web server, instead of the helper of this program. \
    Turn on its web server, without authentication.";
pub(crate) const EXTERNAL_ADDRESS: &str = "Address of the external program";
pub(crate) const PAWNIO: &str = "PawniO Driver";
pub(crate) const PAWNIO_HELP: &str = "Required for low-level hardware access (CPU temps, \
    voltages, etc.). Click Check Status to verify installation.";
pub(crate) const PAWNIO_UNCHECKED: &str = "Click to check";
pub(crate) const CHECK_STATUS: &str = "Check Status";
pub(crate) const STORAGE: &str = "Storage Monitoring";
pub(crate) const STORAGE_HELP: &str = "Enable storage/disk monitoring. Disable if not needed.";
pub(crate) const STORAGE_INTERVAL: &str = "Storage Polling Interval";
pub(crate) const STORAGE_INTERVAL_HELP: &str =
    "How often to poll storage devices (seconds). Higher values reduce HDD activity.";

pub(crate) const PERFORMANCE: &str = "Performance";
pub(crate) const FRAME_RATE: &str = "Target Frame Rate";
pub(crate) const FRAME_RATE_HELP: &str = "The rate at which panels (including LCD) are \
    rendered (excluding Direct2D acceleration).";
pub(crate) const GRAPH_RATE: &str = "Target graph update rate (ms)";

pub(crate) const REMOTE: &str = "Remote Sensor";
pub(crate) const WEB_SERVER: &str = "Enable webserver";
pub(crate) const WEB_SERVER_HELP: &str = "Act as a webserver to display panels remotely via HTTP.";
pub(crate) const LISTEN_IP: &str = "Listen IP";
pub(crate) const LISTEN_IP_HELP: &str = "IP to run the webserver on.";
pub(crate) const LISTEN_PORT: &str = "Listen Port";
pub(crate) const LISTEN_PORT_HELP: &str = "Port to run the webserver on.";
pub(crate) const REFRESH_RATE: &str = "Refresh Rate";
pub(crate) const REFRESH_RATE_HELP: &str =
    "The target rate at which remote sensor updates in milliseconds.";

pub(crate) const MISC: &str = "Misc";
pub(crate) const APP_DATA: &str = "Application Data";
pub(crate) const APP_DATA_HELP: &str =
    "Go to where all your data is stored. Backing up often is always a good thing.";
pub(crate) const OPEN_FOLDER: &str = "Open Folder";

pub(crate) fn scale(value: f32) -> String {
    format!("{:.0}%", value * 100.0)
}
