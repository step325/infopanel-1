//! A program over plugins of its own: a program folder with the bundled ones, hosts in
//! memory, a network and a judge of folders that the test makes up.

#![allow(dead_code, unused_imports, clippy::unwrap_used)]

mod host;
mod judge;
mod system;

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ip_app::Program;
use ip_app::app::Wiring;
use ip_model::{Settings, write_settings};
use ip_ui::{AppState, Backend, PluginCard, PluginRequest, Request};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use crate::common::{DEMO, Scratch, wiring};
use crate::windows_fake::{Window, until};

pub use host::said;
pub use system::{CLOCK_REPO, FakeSystem};

/// The tests of a file take turns: under Wine `dwrite` faults when the programs of one
/// process make their fonts at the same moment (observed in `legacy_make_typeface`).
pub fn alone() -> MutexGuard<'static, ()> {
    static TURN: Mutex<()> = Mutex::new(());
    TURN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The program over plugins: `plugins.bin` holds `off` and the bundled folders are those
/// of `bundled`.
pub fn program(scratch: &Scratch, system: &FakeSystem, bundled: &[&str]) -> Wiring {
    let mut wiring = wiring(scratch);
    let program = scratch.path().join("program");
    for name in bundled {
        plugin_folder(&program.join("plugins").join(name), name);
    }
    wiring.folders.program = program;
    wiring.plugins = Arc::new(system.clone());
    wiring
}

/// The added plugins in the protected folder of an elevated program.
pub fn protect(scratch: &Scratch, wiring: &mut Wiring) -> PathBuf {
    let external = scratch.path().join("ProgramData/infopanel-rs/plugins");
    wiring.folders.plugins = external.clone();
    wiring.folders.host_data = external.with_file_name("hosts");
    wiring.folders.protected_plugins = true;
    external
}

pub fn plugin_folder(folder: &Path, name: &str) {
    fs::create_dir_all(folder).unwrap();
    fs::write(folder.join(format!("{name}.dll")), b"MZ").unwrap();
    let info = format!("[PluginInfo]\nName={name}\nVersion=1.0.0\n");
    fs::write(folder.join("PluginInfo.ini"), info).unwrap();
}

/// The bytes of an archive with the plugin `name`.
pub fn archive(name: &str) -> Vec<u8> {
    let mut zip = ZipWriter::new(std::io::Cursor::new(Vec::new()));
    zip.start_file(format!("{name}/{name}.dll"), SimpleFileOptions::default())
        .unwrap();
    zip.write_all(b"MZ").unwrap();
    zip.finish().unwrap().into_inner()
}

/// Settings with the data folder of the demo, changed by `change`.
pub fn settings(scratch: &Scratch, change: impl FnOnce(&mut Settings)) {
    let mut settings = Settings::default();
    change(&mut settings);
    let file = scratch.path().join("data/settings.xml");
    fs::write(file, write_settings(&settings)).unwrap();
}

/// The elements of the demo profile, in the place of its own.
pub fn items(scratch: &Scratch, elements: &str) {
    let xml = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?><ArrayOfDisplayItem \
         xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">{elements}\
         </ArrayOfDisplayItem>"
    );
    let file = scratch.path().join(format!("data/profiles/{DEMO}.xml"));
    fs::write(file, xml).unwrap();
}

/// The card of the folder `name`.
pub fn card<'a>(state: &'a AppState, name: &str) -> Option<&'a PluginCard> {
    let mut cards = state.plugins.cards.iter();
    cards.find(|card| card.package.folder_name == name)
}

/// Frames until the plugin of the folder `name` is running.
pub fn running(window: &mut Window, name: &str) {
    until(window, name, |state| {
        card(state, name).is_some_and(|card| !card.modules.is_empty())
    });
}

/// Asks the program what a page would, for what only a window of the system gives.
pub fn ask(window: &mut Window, scratch: &Scratch, request: PluginRequest) {
    let spare = scratch.path().join("spare");
    let store = ip_store::Store::new(ip_store::DataDir::new(spare));
    let state = AppState::new(store, Settings::default(), Default::default());
    let backend: &mut Program = window.state_mut().backend_mut();
    backend.request(&state, Request::Plugin(request));
}
