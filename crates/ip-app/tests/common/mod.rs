//! Scratch folders, the demo data folder and the folders of a program under test.

#![allow(dead_code, clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use ip_app::app::Wiring;
use ip_app::{Hardware, Shell, SystemPlugins};
use ip_platform::{AppFolders, PlatformError, SystemListener, SystemThread};
use ip_sensors::pawnio::Status;
use ip_transport::{DeviceEnumerator, DeviceOpener, FakeEnumerator, FakeOpener};

/// The profile of the demo data folder.
pub const DEMO: &str = "5f0c2b7a-1d34-4a8e-9b61-2c7d9e0a4f15";

/// A folder of its own, removed when dropped, with what was put beside it.
pub struct Scratch(PathBuf);

impl Scratch {
    pub fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("ip-app-{}-{number}", std::process::id());
        let path = std::env::temp_dir().join(name);
        drop(fs::remove_dir_all(&path));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        drop(fs::remove_dir_all(&self.0));
    }
}

pub fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

pub fn demo_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/demo")
}

/// The folder of the built programs, where `infopanel-svg` is left by cargo.
pub fn built_programs() -> PathBuf {
    let test = std::env::current_exe().unwrap();
    test.parent().unwrap().parent().unwrap().to_path_buf()
}

/// The folders of a program whose data is `scratch/data` and whose original is
/// `scratch/original`, neither created.
pub fn folders(scratch: &Scratch) -> AppFolders {
    let data = scratch.path().join("data");
    AppFolders {
        logs: data.join("logs"),
        plugins: data.join("plugins"),
        host_data: data.clone(),
        data,
        original: scratch.path().join("original"),
        program: built_programs(),
        protected_plugins: false,
        data_leads: None,
    }
}

/// Every file under `folder` with its bytes, sorted.
pub fn files(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut found = Vec::new();
    let Ok(entries) = fs::read_dir(folder) else {
        return found;
    };
    for entry in entries {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(files(&path));
        } else {
            let bytes = fs::read(&path).unwrap();
            found.push((path, bytes));
        }
    }
    found.sort();
    found
}

/// The text of every log file of `folder`.
pub fn logged(folder: &Path) -> String {
    let logs = files(folder).into_iter();
    logs.map(|(_, bytes)| String::from_utf8_lossy(&bytes).into_owned())
        .collect()
}

/// The program over a copy of the demo data in `scratch/data`.
pub fn wiring(scratch: &Scratch) -> Wiring {
    copy_tree(&demo_folder(), &scratch.path().join("data"));
    Wiring {
        folders: folders(scratch),
        demo_sensors: true,
        hardware: Arc::new(Bench::default()),
        plugins: Arc::new(SystemPlugins),
        shell: Arc::new(NoShell),
        startup: None,
        owns_process: false,
    }
}

/// The USB devices as a test says, none unless it says so: never those of this
/// computer.
#[derive(Debug, Clone, Default)]
pub struct Bench {
    pub devices: FakeEnumerator,
    pub opener: FakeOpener,
    /// The driver of the sensors, as the test says; none to have unless it does.
    pub driver: Arc<Mutex<Option<Status>>>,
}

impl Hardware for Bench {
    fn enumerator(&self) -> Box<dyn DeviceEnumerator> {
        Box::new(self.devices.clone())
    }

    fn opener(&self) -> Box<dyn DeviceOpener> {
        Box::new(self.opener.clone())
    }

    fn judges_drivers(&self) -> bool {
        true
    }

    fn pawnio(&self) -> Option<Status> {
        *self.driver.lock().unwrap()
    }
}

/// No icon and no events of the system: never those of this computer.
#[derive(Debug, Clone, Copy)]
pub struct NoShell;

impl Shell for NoShell {
    fn start(&self, _: SystemListener) -> Result<SystemThread, PlatformError> {
        Err(PlatformError::Unsupported("a system thread in a test"))
    }
}

/// The identifier of the profile [`add_profile`] adds.
pub const OTHER: &str = "11111111-1111-1111-1111-111111111111";

/// A second profile after "Demo", active, with `extra` XML in it and no elements.
pub fn add_profile(data: &Path, name: &str, extra: &str) {
    let list = data.join("profiles.xml");
    let text = fs::read_to_string(&list).unwrap();
    let added = format!(
        "<Profile><Guid>{OTHER}</Guid><Name>{name}</Name><Width>200</Width>\
         <Height>100</Height><Active>true</Active>{extra}</Profile></ArrayOfProfile>"
    );
    fs::write(list, text.replace("</ArrayOfProfile>", &added)).unwrap();
}
