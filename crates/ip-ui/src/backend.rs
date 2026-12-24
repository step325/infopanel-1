//! What the interface asks of the program that runs it.

use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use eframe::egui;
use ip_dotnet::DateTimeValue;
use ip_editor::Bounds;
use ip_model::{DisplayItem, Guid, Profile};
use ip_platform::{Monitor, PressedKey};
use ip_sensors::pawnio;

use crate::{AppState, PanelFamily, PanelModelInfo, Request};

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
    /// The items of the session of a profile changed, not saved yet: its window has to
    /// follow (`EditSession::items`).
    Items(Guid),
}

/// Wakes the interface from another thread, so that [`Backend::poll`] is called.
#[derive(Debug, Clone)]
pub struct Waker(pub(crate) egui::Context);

impl Waker {
    /// Asks for one more round of the interface, also while the window is hidden.
    pub fn wake(&self) {
        self.0.request_repaint();
    }

    /// Asks for one more round once `wait` has passed, for what is due later.
    pub fn wake_after(&self, wait: Duration) {
        self.0.request_repaint_after(wait);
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

    /// Does what the interface asks; the answer comes later into the state.
    fn request(&mut self, state: &AppState, request: Request);

    /// What the drivers know of the model of a saved panel, `None` if they do not know
    /// it. `model` is its name as the settings file writes it.
    fn panel_model(
        &self,
        family: PanelFamily,
        device_id: &str,
        model: &str,
    ) -> Option<PanelModelInfo>;

    /// The monitors, with their declared names.
    fn monitors(&mut self) -> Vec<Monitor>;

    /// The installed font families, in the order of the list.
    fn fonts(&mut self) -> Vec<String>;

    /// The names of the running processes, this one excluded.
    fn processes(&mut self) -> Vec<String>;

    /// The IPv4 addresses of the Ethernet and Wi-Fi adapters.
    fn listen_addresses(&mut self) -> Vec<Ipv4Addr>;

    /// The oldest press not given yet, then forgotten; `None` when there are no more.
    /// It is asked every round until it answers `None`; the interface keeps each press
    /// for the round that has the event of `egui` for it, and gives it to the box that
    /// has the focus then, or to none.
    ///
    /// `egui` does not tell the keypad from the main keyboard, the signs of the layout,
    /// Ctrl+Insert from Ctrl+C, the Windows key, or what AltGr holds. Where this answers,
    /// what `egui` says of the keyboard is ignored from then on; where it never does, the
    /// combination is guessed from `egui`.
    ///
    /// The queue is filled by the hook of the messages that the program hands to
    /// [`crate::run`], with new presses alone, no automatic repeat. Which messages the hook
    /// keeps from Windows is another question, repeats included: see the whole rule there.
    /// This method takes from the front of that queue.
    fn take_pressed_key(&mut self) -> Option<PressedKey>;

    /// The PawnIO driver of this computer.
    fn pawnio_status(&mut self) -> pawnio::Status;

    /// The rectangle an item covers on the canvas of its profile, before its rotation,
    /// as whoever draws it knows; `None` if it covers nothing. It starts at the X and Y
    /// of the item and, for a text, takes in the glow.
    fn measure(&self, profile: &Profile, item: &DisplayItem) -> Option<Bounds>;

    /// The date and time of now, for the preview of the formats.
    fn local_time(&mut self) -> DateTimeValue;

    /// The date and time of this computer at `at`.
    fn local_time_of(&mut self, at: SystemTime) -> DateTimeValue;

    /// The names of the styles of an installed family, in the order of the system.
    fn font_styles(&mut self, family: &str) -> Vec<String>;

    /// Asks for a file with one of these extensions, without the dot.
    fn pick_file(&mut self, extensions: &[&str]) -> Option<PathBuf>;

    /// Asks for any number of files with one of these extensions, without the dot;
    /// none if the user gives up.
    fn pick_files(&mut self, extensions: &[&str]) -> Vec<PathBuf>;

    /// Asks for a folder.
    fn pick_folder(&mut self) -> Option<PathBuf>;

    /// Shows a folder in the file manager.
    fn open_folder(&mut self, path: &Path);

    /// Opens an address in the browser.
    fn open_link(&mut self, url: &str);

    /// Opens a file with the program the system uses for it.
    fn open_file(&mut self, path: &Path);
}
