//! A backend that answers what a test prepares and records what it is asked.

use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};

use ip_model::Guid;
use ip_platform::{Monitor, Rect};
use ip_sensors::pawnio;
use ip_ui::{AppState, Backend, Change};

/// A monitor without scaling.
pub fn monitor(number: u8, x: i32, width: i32, height: i32, primary: bool) -> Monitor {
    let bounds = Rect {
        x,
        y: 0,
        width,
        height,
    };
    Monitor {
        device_name: format!(r"\\.\DISPLAY{number}"),
        friendly_name: None,
        bounds,
        work_area: bounds,
        dpi: 96,
        primary,
    }
}

#[derive(Debug)]
pub struct Fake {
    pub changes: Vec<Change>,
    pub monitors: Vec<Monitor>,
    pub processes: Vec<String>,
    pub addresses: Vec<Ipv4Addr>,
    pub pawnio: pawnio::Status,
    pub file: Option<PathBuf>,
    pub folder: Option<PathBuf>,
    pub asked_extensions: Vec<String>,
    pub opened_folders: Vec<PathBuf>,
    pub opened_links: Vec<String>,
    /// The previews asked for at the last `poll`.
    pub wanted: Vec<Guid>,
}

impl Default for Fake {
    fn default() -> Self {
        Self {
            changes: Vec::new(),
            monitors: vec![
                monitor(1, 0, 1920, 1080, true),
                monitor(2, 1920, 800, 480, false),
            ],
            processes: vec!["steam".into(), "chrome".into(), "Code".into()],
            addresses: Vec::new(),
            pawnio: pawnio::Status::NotInstalled,
            file: None,
            folder: None,
            asked_extensions: Vec::new(),
            opened_folders: Vec::new(),
            opened_links: Vec::new(),
            wanted: Vec::new(),
        }
    }
}

impl Backend for Fake {
    fn poll(&mut self, state: &mut AppState) {
        self.wanted = state.wanted_previews().to_vec();
    }

    fn changed(&mut self, _state: &AppState, change: Change) {
        self.changes.push(change);
    }

    fn monitors(&mut self) -> Vec<Monitor> {
        self.monitors.clone()
    }

    fn fonts(&mut self) -> Vec<String> {
        vec!["Arial".into(), "Consolas".into()]
    }

    fn processes(&mut self) -> Vec<String> {
        self.processes.clone()
    }

    fn listen_addresses(&mut self) -> Vec<Ipv4Addr> {
        self.addresses.clone()
    }

    fn pawnio_status(&mut self) -> pawnio::Status {
        self.pawnio
    }

    fn pick_file(&mut self, extensions: &[&str]) -> Option<PathBuf> {
        self.asked_extensions = extensions.iter().map(|&e| e.to_owned()).collect();
        self.file.clone()
    }

    fn pick_folder(&mut self) -> Option<PathBuf> {
        self.folder.clone()
    }

    fn open_folder(&mut self, path: &Path) {
        self.opened_folders.push(path.to_path_buf());
    }

    fn open_link(&mut self, url: &str) {
        self.opened_links.push(url.to_owned());
    }
}
