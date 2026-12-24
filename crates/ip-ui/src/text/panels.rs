//! The USB panels page (`UsbPanelsPage.xaml`).

use ip_model::{DisplayMask, LcdRotation};

use crate::PanelFamily;

pub(crate) const HEADING: &str = "USB Panels";
pub(crate) const DISCOVER: &str = "Discover Devices";
pub(crate) const PROFILE: &str = "Profile";
pub(crate) const ROTATION: &str = "Rotation";
pub(crate) const ENABLED: &str = "Enabled";
pub(crate) const REMOVE: &str = "Remove Device";
pub(crate) const ADVANCED: &str = "Advanced";
pub(crate) const BRIGHTNESS: &str = "Brightness";
pub(crate) const TARGET_FPS: &str = "Target FPS";
pub(crate) const JPEG_QUALITY: &str = "JPEG Quality";
pub(crate) const FLICKER_FIX: &str = "Flicker Fix";
pub(crate) const MASK: &str = "Mask";
pub(crate) const SCREEN_SWITCH: &str = "ScreenSwitch";
pub(crate) const BEADA_TOOLS: &str = "BeadaTools";
pub(crate) const BEADA_TOOLS_URL: &str = "https://www.nxelec.com/service/beadatools/";
pub(crate) const ROTATIONS: [(LcdRotation, &str); 4] = [
    (LcdRotation::RotateNone, "No rotation"),
    (LcdRotation::Rotate90, "Rotate 90°"),
    (LcdRotation::Rotate180, "Rotate 180°"),
    (LcdRotation::Rotate270, "Rotate 270°"),
];
pub(crate) const MASKS: [(DisplayMask, &str); 3] = [
    (DisplayMask::None, "None"),
    (DisplayMask::RoundedLeft, "Rounded Left"),
    (DisplayMask::RoundedAll, "Rounded All"),
];
pub(crate) const WRONG_DRIVER: &str = "Wrong USB Driver";
pub(crate) const SEARCH_FAILED: &str = "The search failed";

pub(crate) const NOT_FOUND: &str = "The panel was not found. Check its cable.";
pub(crate) const AMBIGUOUS: &str = "Several panels could be this one: choose it again from the \
     list with Discover Devices.";
pub(crate) const BUSY: &str = "Another session of the program is using this panel.";
pub(crate) const OTHER_FAMILY: &str = "The saved device is a panel of another family: choose \
     the panel again from the list.";
pub(crate) const NO_VIDEO: &str = "The video interface of the panel was not found: its driver \
     may be missing.";
pub(crate) const UNFINISHED: &str = "A transfer was cut short: unplug the panel and plug it in \
     again.";

pub(crate) fn title(family: PanelFamily) -> &'static str {
    match family {
        PanelFamily::Beada => "BeadaPanel Displays",
        PanelFamily::Turing => "Turzx Displays",
        PanelFamily::LianLi => "Lian Li Displays",
        PanelFamily::Thermalright => "Thermalright Displays",
        PanelFamily::Thermaltake => "Thermaltake / ASRock LCD",
        PanelFamily::Jl => "Jungle Leopard / Hongtai",
        PanelFamily::Jonsbo => "Jonsbo",
        PanelFamily::Vmax => "VMAX Displays",
    }
}

pub(crate) fn subtitle(family: PanelFamily) -> &'static str {
    match family {
        PanelFamily::Beada => "Configure and run multiple BeadaPanel devices simultaneously.",
        PanelFamily::Turing => "Configure and run multiple Turzx devices simultaneously.",
        PanelFamily::LianLi => "Configure and run multiple Lian Li devices simultaneously.",
        PanelFamily::Thermalright => "Configure and run Thermalright USB LCD panels.",
        PanelFamily::Thermaltake => {
            "Configure and run Thermaltake, ASRock, and compatible USB LCD panels."
        }
        PanelFamily::Jl => {
            "JL Chill Arc 360, MSI EZ Display, and other Hongtai-based cooler displays. CDC \
             serial @ 2 Mbaud."
        }
        PanelFamily::Jonsbo => "Jonsbo DS916, DS339, and other Jonsbo displays.",
        PanelFamily::Vmax => "Configure and run VMAX serial LCD panels.",
    }
}

/// What a panel that is enabled but not running says.
pub(crate) fn not_running(family: PanelFamily) -> Option<&'static str> {
    match family {
        PanelFamily::Jl | PanelFamily::Jonsbo => {
            Some("Display is not running. Check the COM port and connection.")
        }
        // The VMAX card shows the error alone.
        PanelFamily::Vmax => None,
        _ => Some("Display is not running. Check your USB connection and try again."),
    }
}

pub(crate) fn running(frames_per_second: u32, frame_time_ms: u64) -> String {
    format!("Panel is running: {frames_per_second} FPS @ {frame_time_ms}ms")
}

/// The sizes of a `BeadaPanel` are written with `×`, the others with `x`.
pub(crate) fn dimensions(family: PanelFamily, width: u32, height: u32) -> String {
    let by = if family == PanelFamily::Beada {
        '×'
    } else {
        'x'
    };
    format!("Dimensions: {width}{by}{height}")
}

pub(crate) fn place(device_id: &str, location: &str) -> String {
    format!("{device_id} - {location}")
}

pub(crate) fn with_firmware(dimensions: &str, firmware: &str) -> String {
    format!("{dimensions} | Firmware: v{firmware}")
}

pub(crate) fn wrong_driver(driver: &str) -> String {
    format!(
        "Thermalright panel has wrong USB driver ({driver}). Use Zadig to install WinUSB driver."
    )
}

pub(crate) fn several(saved: &str) -> String {
    format!("Several panels answer to {saved}. Choose which one this entry drives.")
}

pub(crate) fn use_panel(device_id: &str, location: &str) -> String {
    format!("Use {device_id} ({location})")
}
