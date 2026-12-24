//! The notification icon (`MainWindow.xaml:166-262`): its menu, its image and the
//! texts of its notifications.

mod ico;

pub use ico::icon_image;

/// The icon of the original program.
pub const ORIGINAL_ICON: &[u8] = include_bytes!("../../../InfoPanel/Resources/Images/favicon.ico");

/// What the user chose from the icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuCommand {
    /// Show the window; also a click on the icon.
    Open,
    /// The page of the profiles.
    Profiles,
    /// The editor.
    Design,
    /// The page of the updates.
    Updates,
    /// The page of the plugins.
    Plugins,
    /// The page of the USB panels.
    UsbPanels,
    /// The settings.
    Settings,
    /// The log.
    Logs,
    /// About the program.
    About,
    /// End the program, even when closing the window only minimizes it.
    Exit,
}

/// One row of the menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuEntry {
    /// A choice and its text.
    Item(MenuCommand, &'static str),
    /// A line between groups.
    Separator,
}

/// The menu of the original, in its order.
pub const MENU: [MenuEntry; 13] = [
    MenuEntry::Item(MenuCommand::Open, "Open"),
    MenuEntry::Separator,
    MenuEntry::Item(MenuCommand::Profiles, "Profiles"),
    MenuEntry::Item(MenuCommand::Design, "Design"),
    MenuEntry::Separator,
    MenuEntry::Item(MenuCommand::Updates, "Updates"),
    MenuEntry::Item(MenuCommand::Plugins, "Plugins"),
    MenuEntry::Item(MenuCommand::UsbPanels, "USB Panels"),
    MenuEntry::Item(MenuCommand::Settings, "Settings"),
    MenuEntry::Item(MenuCommand::Logs, "Logs"),
    MenuEntry::Item(MenuCommand::About, "About"),
    MenuEntry::Separator,
    MenuEntry::Item(MenuCommand::Exit, "Exit"),
];

impl MenuCommand {
    /// The number of the choice in the menu of the system, where zero is none.
    pub fn id(self) -> u32 {
        self as u32 + 1
    }

    /// The command with this number.
    pub fn from_id(id: u32) -> Option<Self> {
        MENU.iter().find_map(|entry| match entry {
            MenuEntry::Item(command, _) if command.id() == id => Some(*command),
            _ => None,
        })
    }
}

/// Writes `text` into a buffer of Windows, cut to leave the final NUL and never in the
/// middle of a character.
pub fn copy_wide(into: &mut [u16], text: &str) {
    into.fill(0);
    let room = into.len().saturating_sub(1);
    let mut at = 0;
    for character in text.chars() {
        let end = at + character.len_utf16();
        if end > room {
            return;
        }
        character.encode_utf16(&mut into[at..end]);
        at = end;
    }
}
