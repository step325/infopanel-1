//! A made up Windows computer with a data folder to upgrade, for the tests of the
//! elevated program.

#![allow(dead_code, clippy::unwrap_used)]

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use ip_app::AppError;
use ip_app::app::{Wiring, run_window};
use ip_app::logging::Log;
use ip_app::mailbox;
use ip_app::session::Event;
use ip_app::startup::{Mode, load_settings, open_store};
use ip_model::{DisplayItem, DisplayItems, Guid, ImageItem, Listed, Profile, Profiles};
use ip_platform::{AppFolders, SystemFolders};
use ip_store::{DataDir, Platform, Store, fresh_settings};

use crate::common::{Scratch, built_programs, files};
use crate::windows_fake::{fake_windows, headless};

pub const PROFILE: [u8; 16] = [7; 16];

pub struct Machine {
    pub scratch: Scratch,
    pub folders: AppFolders,
}

/// A computer whose user has a data folder with settings that still name absolute paths
/// and a profile that names a picture of that user.
pub fn machine() -> Machine {
    let scratch = Scratch::new();
    let root = scratch.path().to_path_buf();
    for folder in ["local", "all/infopanel-rs/plugins", "program", "user"] {
        fs::create_dir_all(root.join(folder)).unwrap();
    }
    let picture = root.join("user/private.png");
    fs::write(&picture, "private").unwrap();
    let system = SystemFolders {
        profile: Some(root.clone()),
        program_files: vec![root.join("Program Files")],
        windows: Some(root.join("Windows")),
        on_network: None,
        user: Some("S-1-5-21-1-2-3-1001".into()),
    };
    let variables = |name: &str| match name {
        "LOCALAPPDATA" => Some(root.join("local").into()),
        "ProgramData" => Some(root.join("all").into()),
        _ => None,
    };
    let program = root.join("program/infopanel-rs.exe");
    let found = AppFolders::find(Platform::Windows, variables, &program, None, &system);
    let mut folders = found.unwrap();
    let store = Store::new(DataDir::new(folders.data.clone()));
    let mut settings = fresh_settings();
    settings.version = 114;
    store.save_settings(&settings).unwrap();
    save_pictures(&store, &[&picture]);
    let profile = Profile {
        guid: Guid::from_bytes(PROFILE),
        name: "Mine".to_owned(),
        active: true,
        width: 100,
        height: 50,
        ..Profile::default()
    };
    let list = Profiles {
        profiles: vec![Listed::Known(profile)],
        ..Profiles::default()
    };
    store.save_profiles(&list).unwrap();
    // What the program reads beside itself, as the helper of the SVG files.
    folders.program = built_programs();
    Machine { scratch, folders }
}

/// The elements of the profile: one picture for each file, by its absolute path.
fn save_pictures(store: &Store, files: &[&Path]) {
    let images = files.iter().map(|path| {
        let mut image = ImageItem::default();
        image.image.file_path = Some(path.to_str().unwrap().to_owned());
        DisplayItem::Image(image)
    });
    let items = DisplayItems {
        items: images.collect(),
        ..DisplayItems::default()
    };
    store
        .save_items(&Guid::from_bytes(PROFILE), &items)
        .unwrap();
}

impl Machine {
    /// Makes the profile name these files in the place of the picture it has.
    pub fn name_pictures(&self, files: &[&Path]) {
        save_pictures(&Store::new(DataDir::new(self.folders.data.clone())), files);
    }

    pub fn data(&self, path: &str) -> PathBuf {
        self.folders.data.join(path)
    }

    /// Every file of the computer that is not of the data folder.
    pub fn outside(&self) -> Vec<(PathBuf, Vec<u8>)> {
        let mut found = files(self.scratch.path());
        let beside = self.scratch.path().join("local");
        found.retain(|(path, _)| !path.starts_with(&beside));
        found
    }

    /// Makes `data/path` a link to `to`, a folder of the computer.
    pub fn lead(&self, path: &str, to: &str) -> PathBuf {
        let to = self.scratch.path().join(to);
        fs::create_dir_all(&to).unwrap();
        let at = self.data(path);
        fs::create_dir_all(at.parent().unwrap()).unwrap();
        symlink(to, &at).unwrap();
        at
    }

    /// As the program starts, up to the settings.
    pub fn start(&self) -> Result<(), AppError> {
        let (store, _) = open_store(&self.folders)?;
        load_settings(&store, Mode::Run, &Log::silent())?;
        Ok(())
    }

    pub fn wiring(&self) -> Wiring {
        Wiring {
            folders: self.folders.clone(),
            demo_sensors: true,
            hardware: std::sync::Arc::new(crate::common::Bench::default()),
            plugins: std::sync::Arc::new(ip_app::SystemPlugins),
            shell: std::sync::Arc::new(crate::common::NoShell),
            startup: None,
            owns_process: false,
        }
    }

    /// The whole program, asked to end as soon as its windows are there.
    pub fn run(&self) -> Result<(), AppError> {
        let events = mailbox();
        let quit = events.0.clone();
        let windows = fake_windows(move |_| quit.send(Event::Quit).unwrap_or_default());
        run_window(&self.wiring(), events, windows, headless)
    }
}
