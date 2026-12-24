//! The program as the interface sees it (`ip_ui::Backend`).

use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use ip_dotnet::DateTimeValue;
use ip_model::{DisplayItem, Profile};
use ip_platform::{Monitor, PressedKey};
use ip_render::FontLibrary;
use ip_sensors::pawnio;
use ip_ui::{AppState, Backend, Bounds, Change, PanelFamily, PanelModelInfo, Request, Waker};

use super::sensors::lacking;
use super::{Program, SOURCE};

impl Backend for Program {
    fn started(&mut self, waker: Waker) {
        self.mail.wakes_with(waker.clone());
        // For what arrived while there was nothing to wake.
        waker.wake();
        self.waker = Some(waker);
    }

    fn poll(&mut self, state: &mut AppState) {
        self.round(state);
        if let Some(waker) = &self.waker
            && !self.finished
        {
            self.wake_later(waker);
        }
    }

    fn changed(&mut self, state: &AppState, change: Change) {
        self.heard_change(state, change);
    }

    fn closing(&mut self, state: &AppState) {
        self.close(state);
    }

    fn request(&mut self, _state: &AppState, request: Request) {
        self.ask(request);
    }

    fn panel_model(
        &self,
        family: PanelFamily,
        device_id: &str,
        model: &str,
    ) -> Option<PanelModelInfo> {
        self.panel_shown(family, device_id, model)
    }

    fn monitors(&mut self) -> Vec<Monitor> {
        let found = ip_platform::monitors();
        found.unwrap_or_else(|error| {
            self.log.warning(SOURCE, &format!("monitors: {error}"));
            Vec::new()
        })
    }

    fn fonts(&mut self) -> Vec<String> {
        self.fonts.get_or_insert_with(FontLibrary::new).families()
    }

    fn processes(&mut self) -> Vec<String> {
        ip_platform::running_processes()
    }

    fn listen_addresses(&mut self) -> Vec<Ipv4Addr> {
        ip_platform::adapter_addresses()
    }

    fn take_pressed_key(&mut self) -> Option<PressedKey> {
        self.keyboard.take()
    }

    fn pawnio_status(&mut self) -> pawnio::Status {
        self.watch_driver();
        let status = self.hardware.pawnio();
        self.driver_lacking = status.is_some_and(lacking);
        status.unwrap_or(pawnio::Status::NotInstalled)
    }

    fn measure(&self, _profile: &Profile, item: &DisplayItem) -> Option<Bounds> {
        self.studio.lock().measured.bounds(item)
    }

    fn local_time(&mut self) -> DateTimeValue {
        crate::clock::local_now()
    }

    fn local_time_of(&mut self, at: SystemTime) -> DateTimeValue {
        crate::clock::local_at(at)
    }

    fn font_styles(&mut self, family: &str) -> Vec<String> {
        self.fonts
            .get_or_insert_with(FontLibrary::new)
            .styles(family)
    }

    fn pick_file(&mut self, extensions: &[&str]) -> Option<PathBuf> {
        let chosen = self.dialogs.file(extensions);
        self.accepted(chosen.into_iter().collect()).pop()
    }

    fn pick_files(&mut self, extensions: &[&str]) -> Vec<PathBuf> {
        let chosen = self.dialogs.files(extensions);
        self.accepted(chosen)
    }

    fn pick_folder(&mut self) -> Option<PathBuf> {
        let chosen = self.dialogs.folder();
        self.accepted(chosen.into_iter().collect()).pop()
    }

    fn open_folder(&mut self, path: &Path) {
        self.open_target(path.to_string_lossy().into_owned());
    }

    fn open_link(&mut self, url: &str) {
        self.open_target(url.to_owned());
    }

    fn open_file(&mut self, path: &Path) {
        self.open_target(path.to_string_lossy().into_owned());
    }
}
