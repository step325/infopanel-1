//! What only the interface knows, and what it reads from the system when a page opens.

use ip_platform::Monitor;
use ip_sensors::pawnio;

use crate::dialog::Dialog;
use crate::logs::Log;
use crate::pages::{DesignView, HotkeyForm, PluginsView, settings_addresses};
use crate::picture::Pictures;
use crate::toast::Toasts;
use crate::{Backend, Page, Thumbnail};

/// The state of the interface itself.
#[derive(Default)]
pub(crate) struct View {
    pub toasts: Toasts,
    pub dialog: Option<Dialog>,
    pub pictures: Pictures,
    pub thumbnails: Pictures<Thumbnail>,
    pub design: DesignView,
    pub hotkey: HotkeyForm,
    /// No event of those that arrived is left for a later round.
    pub batch_ends: bool,
    /// The system has told a press: what `egui` says of the keyboard is not heard again.
    pub system_tells: bool,
    pub plugins: PluginsView,
    /// The text of the Logs page, read when it is entered.
    pub log: Option<Log>,
    /// The properties of the selected profile are shown.
    pub detail_open: bool,
    pub monitors: Vec<Monitor>,
    pub fonts: Vec<String>,
    /// The entries of the list of the addresses of the web server.
    pub addresses: Vec<String>,
    pub pawnio: Option<pawnio::Status>,
    shown: Option<Page>,
}

impl View {
    /// Reads again what a page shows of the system when it is entered, so that a
    /// monitor or an adapter plugged in meanwhile appears.
    pub(crate) fn enter(&mut self, page: Page, backend: &mut dyn Backend) {
        if self.shown.replace(page) == Some(page) {
            return;
        }
        match page {
            Page::Logs => self.log = None,
            Page::Profiles => {
                self.monitors = backend.monitors();
                if self.fonts.is_empty() {
                    self.fonts = backend.fonts();
                }
            }
            Page::Design if self.fonts.is_empty() => {
                self.fonts = backend.fonts();
            }
            Page::Settings => {
                self.addresses = settings_addresses(&backend.listen_addresses());
            }
            _ => {}
        }
    }
}
