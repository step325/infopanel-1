//! The pages of the side menu.

use crate::text::menu;

/// A page of the main window. The account page of the original does not exist: there is
/// no account.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Page {
    /// Welcome and shortcuts.
    #[default]
    Home,
    /// The list of profiles.
    Profiles,
    /// The editor.
    Design,
    /// New versions.
    Updates,
    /// Plugins.
    Plugins,
    /// USB panels.
    UsbPanels,
    /// Settings.
    Settings,
    /// The log of the run.
    Logs,
    /// Version, license and credits.
    About,
}

impl Page {
    /// The pages at the top of the menu.
    pub(crate) const MAIN: [Self; 3] = [Self::Home, Self::Profiles, Self::Design];
    /// Those at its bottom.
    pub(crate) const FOOTER: [Self; 6] = [
        Self::Updates,
        Self::Plugins,
        Self::UsbPanels,
        Self::Settings,
        Self::Logs,
        Self::About,
    ];

    /// The name in the menu.
    pub fn title(self) -> &'static str {
        match self {
            Self::Home => menu::HOME,
            Self::Profiles => menu::PROFILES,
            Self::Design => menu::DESIGN,
            Self::Updates => menu::UPDATES,
            Self::Plugins => menu::PLUGINS,
            Self::UsbPanels => menu::USB_PANELS,
            Self::Settings => menu::SETTINGS,
            Self::Logs => menu::LOGS,
            Self::About => menu::ABOUT,
        }
    }

    /// What the closed menu shows: the fonts of egui hold no icons.
    pub(crate) fn short(self) -> &'static str {
        match self {
            Self::Home => "Ho",
            Self::Profiles => "Pr",
            Self::Design => "De",
            Self::Updates => "Up",
            Self::Plugins => "Pl",
            Self::UsbPanels => "US",
            Self::Settings => "Se",
            Self::Logs => "Lo",
            Self::About => "Ab",
        }
    }
}
