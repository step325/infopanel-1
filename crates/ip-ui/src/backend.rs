//! What the interface asks of the program that runs it.

use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};

use eframe::egui;
use ip_model::Guid;
use ip_platform::Monitor;
use ip_sensors::pawnio;

use crate::AppState;

/// What the interface changed, told once the state holds the new value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    /// Something of [`AppState::settings`]: to be saved and put into effect. Nothing is
    /// saved by the interface.
    Settings,
    /// The properties of a profile, not saved yet: its window has to follow.
    Profile(Guid),
    /// The list of profiles, already saved: added, removed, switched or reverted.
    ProfileList,
    /// A profile just imported, already saved: its HWiNFO sensors may be those of another
    /// computer.
    Imported(Guid),
}

/// Wakes the interface from another thread, so that [`Backend::poll`] is called.
#[derive(Debug, Clone)]
pub struct Waker(pub(crate) egui::Context);

impl Waker {
    /// Asks for one more round of the interface, also while the window is hidden.
    pub fn wake(&self) {
        self.0.request_repaint();
    }
}

/// The system and the services, seen from the interface. Every call comes from the
/// thread of the interface.
pub trait Backend {
    /// Called once when the window exists.
    fn started(&mut self, waker: Waker) {
        let _ = waker;
    }

    /// Called before every round: the place to hand over previews, notices and the
    /// requests of the notification icon.
    fn poll(&mut self, state: &mut AppState) {
        let _ = state;
    }

    /// Told of every change.
    fn changed(&mut self, state: &AppState, change: Change);

    /// Called when the window closes for good.
    fn closing(&mut self, state: &AppState) {
        let _ = state;
    }

    /// The monitors, with their declared names.
    fn monitors(&mut self) -> Vec<Monitor>;

    /// The installed font families, in the order of the list.
    fn fonts(&mut self) -> Vec<String>;

    /// The names of the running processes, this one excluded.
    fn processes(&mut self) -> Vec<String>;

    /// The IPv4 addresses of the Ethernet and Wi-Fi adapters.
    fn listen_addresses(&mut self) -> Vec<Ipv4Addr>;

    /// The PawnIO driver of this computer.
    fn pawnio_status(&mut self) -> pawnio::Status;

    /// Asks for a file with one of these extensions, without the dot.
    fn pick_file(&mut self, extensions: &[&str]) -> Option<PathBuf>;

    /// Asks for a folder.
    fn pick_folder(&mut self) -> Option<PathBuf>;

    /// Shows a folder in the file manager.
    fn open_folder(&mut self, path: &Path);

    /// Opens an address in the browser.
    fn open_link(&mut self, url: &str);
}
