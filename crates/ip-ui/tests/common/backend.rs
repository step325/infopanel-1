//! A backend that answers what a test prepares and records what it is asked.

use std::collections::VecDeque;
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use ip_dotnet::{DateTimeValue, DayOfWeek};
use ip_model::{DisplayItem, Guid, Profile};
use ip_platform::{Monitor, Rect};
use ip_sensors::pawnio;
use ip_ui::{AppState, Backend, Bounds, Change, PanelFamily, PanelModelInfo, PressedKey, Request};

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
    /// What `take_pressed_key` answers, oldest first.
    pub pressed: VecDeque<PressedKey>,
    pub file: Option<PathBuf>,
    pub files: Vec<PathBuf>,
    pub folder: Option<PathBuf>,
    pub asked_extensions: Vec<String>,
    pub opened_folders: Vec<PathBuf>,
    pub opened_links: Vec<String>,
    pub opened_files: Vec<PathBuf>,
    pub requests: Vec<Request>,
    /// The previews asked for at the last `poll`.
    pub wanted: Vec<Guid>,
    /// How many times the interface said it was closing.
    pub closed: usize,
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
            pressed: VecDeque::new(),
            file: None,
            files: Vec::new(),
            folder: None,
            asked_extensions: Vec::new(),
            opened_folders: Vec::new(),
            opened_links: Vec::new(),
            opened_files: Vec::new(),
            requests: Vec::new(),
            wanted: Vec::new(),
            closed: 0,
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

    fn closing(&mut self, _state: &AppState) {
        self.closed += 1;
    }

    fn request(&mut self, _state: &AppState, request: Request) {
        self.requests.push(request);
    }

    fn panel_model(&self, _family: PanelFamily, _id: &str, model: &str) -> Option<PanelModelInfo> {
        Some(PanelModelInfo {
            name: format!("Model {model}"),
            width: 1920,
            height: 480,
            jpeg_quality: model != "AliVision320x240",
        })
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

    fn take_pressed_key(&mut self) -> Option<PressedKey> {
        self.pressed.pop_front()
    }

    fn pawnio_status(&mut self) -> pawnio::Status {
        self.pawnio
    }

    /// Every item but a group covers 100 by 20 from its position; a shape its size.
    fn measure(&self, _profile: &Profile, item: &DisplayItem) -> Option<Bounds> {
        let base = item.base()?;
        let (width, height) = match item {
            DisplayItem::Group(_) => return None,
            DisplayItem::Shape(shape) => (shape.width, shape.height),
            _ => (100, 20),
        };
        let (left, top) = (base.x as f32, base.y as f32);
        let (right, bottom) = (left + width as f32, top + height as f32);
        Some(Bounds::new(left, top, right, bottom))
    }

    fn local_time(&mut self) -> DateTimeValue {
        DateTimeValue {
            year: 2024,
            month: 12,
            day: 25,
            hour: 15,
            minute: 45,
            second: 30,
            ticks: 0,
            day_of_week: DayOfWeek::Wednesday,
            offset_minutes: 0,
        }
    }

    /// Every file looks written at the same time.
    fn local_time_of(&mut self, _at: SystemTime) -> DateTimeValue {
        self.local_time()
    }

    fn font_styles(&mut self, family: &str) -> Vec<String> {
        match family {
            "Arial" => vec!["Regular".into(), "Bold".into(), "Italic".into()],
            "Consolas" => vec!["Regular".into(), "Bold".into()],
            _ => Vec::new(),
        }
    }

    fn pick_file(&mut self, extensions: &[&str]) -> Option<PathBuf> {
        self.asked_extensions = extensions.iter().map(|&e| e.to_owned()).collect();
        self.file.clone()
    }

    fn pick_files(&mut self, extensions: &[&str]) -> Vec<PathBuf> {
        self.asked_extensions = extensions.iter().map(|&e| e.to_owned()).collect();
        self.files.clone()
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

    fn open_file(&mut self, path: &Path) {
        self.opened_files.push(path.to_path_buf());
    }
}
