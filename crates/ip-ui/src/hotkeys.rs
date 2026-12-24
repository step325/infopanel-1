//! Global hotkeys as the interface writes and names them (`HotkeyBinding.cs:43-56`,
//! `UsbPanelsPage.xaml.cs:295-322`).

mod capture;
mod events;
mod names;
mod round;
mod taken;
mod virtual_codes;

use ip_model::{Key, Modifiers, Shortcut};

use crate::PanelFamily;
use crate::text::hotkeys as text;

pub(crate) use capture::capture_box;
pub(crate) use round::{begin_round, end_round, stop_listening};

/// `DeviceType` of the panels of a family. The original writes the first four and
/// `Vmax`; the others are ours.
pub(crate) fn device_type(family: PanelFamily) -> &'static str {
    match family {
        PanelFamily::Beada => "Beada",
        PanelFamily::Turing => "Turing",
        PanelFamily::LianLi => "LianLi",
        PanelFamily::Thermalright => "Thermalright",
        PanelFamily::Thermaltake => "Thermaltake",
        PanelFamily::Jl => "Jl",
        PanelFamily::Jonsbo => "Jonsbo",
        PanelFamily::Vmax => "Vmax",
    }
}

/// What the two texts of a shortcut mean; one that is not understood counts as none.
pub(crate) fn meaning(shortcut: &Shortcut) -> (Modifiers, Key) {
    let modifiers = Modifiers::from_xml(&shortcut.modifiers);
    let key = Key::from_xml(&shortcut.key);
    (modifiers.unwrap_or_default(), key.unwrap_or_default())
}

/// `Ctrl+Alt+D1`, or nothing while no key is set.
pub(crate) fn chord_text(shortcut: &Shortcut) -> Option<String> {
    let (modifiers, key) = meaning(shortcut);
    if key == Key::default() {
        return None;
    }
    let held = [
        (modifiers.control, "Ctrl"),
        (modifiers.alt, "Alt"),
        (modifiers.shift, "Shift"),
        (modifiers.windows, "Win"),
    ];
    let held = held.iter().filter(|(held, _)| *held);
    let mut names: Vec<&str> = held.map(|(_, name)| *name).collect();
    names.push(virtual_codes::shown_name(key));
    Some(names.join("+"))
}

/// `HotkeyDisplayText`.
pub(crate) fn display(shortcut: &Shortcut) -> String {
    chord_text(shortcut).unwrap_or_else(|| text::NOT_SET.to_owned())
}
