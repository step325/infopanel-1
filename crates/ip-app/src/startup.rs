//! The data folder at the start: folders, first run, settings, profiles and elements.
//! The folder of the C# program is only ever read, and copied at the first start.

mod data;
mod first_profile;
mod place;
mod told;

use std::path::Path;

use ip_model::{Listed, Profile, Profiles, Settings};
use ip_platform::AppFolders;
use ip_store::{Loaded, Store, fresh_settings, migrate_settings};
use ip_ui::{ITEMS_FILE, LIST_FILE, SETTINGS_FILE, Warning};

use crate::AppError;
use crate::logging::Log;
pub use crate::scenes::Scene;
pub use data::open_store;
pub(crate) use data::tidy;
pub(crate) use place::{not_changed, work_beside, work_in};
pub(crate) use told::damaged_list;
use told::{looked, told};

const SOURCE: &str = "startup";

/// Whether the program is starting or a command only looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// The program: what is missing is created and what is old is migrated.
    Run,
    /// A command: nothing is written, moved or restored in the data folder once it is
    /// there, since the program that holds it may be running.
    Tool,
}

/// The folders of the machine, with another data folder when asked.
pub fn folders(data_dir: Option<&Path>) -> Result<AppFolders, AppError> {
    let data = data_dir.map(std::path::absolute).transpose()?;
    Ok(AppFolders::from_environment(data)?)
}

/// `settings.xml`; without a usable one, the settings of a new installation.
pub fn load_settings(store: &Store, mode: Mode, log: &Log) -> Result<Settings, AppError> {
    settings_telling(store, mode, log, &mut Vec::new())
}

/// [`load_settings`], with what the user is to be told.
pub(crate) fn settings_telling(
    store: &Store,
    mode: Mode,
    log: &Log,
    warnings: &mut Vec<Warning>,
) -> Result<Settings, AppError> {
    if mode == Mode::Tool {
        let found = looked(store.peek_settings()?, "settings.xml", log);
        let Some(mut settings) = found else {
            return Ok(fresh_settings());
        };
        settings.normalize();
        migrate_settings(&mut settings);
        return Ok(settings);
    }
    let loaded = store.load_settings()?;
    let missing = matches!(loaded, Loaded::Missing);
    let names = ("settings.xml", SETTINGS_FILE);
    let Some(mut settings) = told(loaded, names, log, warnings) else {
        let settings = fresh_settings();
        // A damaged file is left as it is until the user changes something.
        if missing {
            store.save_settings(&settings)?;
        }
        return Ok(settings);
    };
    settings.normalize();
    let upgrade = store.upgrade(&mut settings)?;
    for path in upgrade.unread.iter().chain(&upgrade.missing_images) {
        let path = path.display();
        log.warning(SOURCE, &format!("left as it was by the upgrade: {path}"));
    }
    if upgrade.skipped > 0 {
        let count = upgrade.skipped;
        let why = "neither an image nor a video, on a network path or a device, or \
                   reached through a link or by a path that is not plain";
        let told = format!("{count} pictures refused by the upgrade, not missing: {why}");
        log.warning(SOURCE, &told);
    }
    Ok(settings)
}

/// `profiles.xml`. Without a usable one the program creates "Profile 1" and a command
/// fails.
pub fn load_profiles(store: &Store, mode: Mode, log: &Log) -> Result<Profiles, AppError> {
    profiles_telling(store, mode, log, &mut Vec::new())
}

/// [`load_profiles`], with what the user is to be told.
pub(crate) fn profiles_telling(
    store: &Store,
    mode: Mode,
    log: &Log,
    warnings: &mut Vec<Warning>,
) -> Result<Profiles, AppError> {
    let names = ("profiles.xml", LIST_FILE);
    let found = match mode {
        Mode::Run => told(store.load_profiles()?, names, log, warnings),
        Mode::Tool => looked(store.peek_profiles()?, "profiles.xml", log),
    };
    let mut profiles = match found {
        Some(profiles) => profiles,
        None if mode == Mode::Tool => return Err(AppError::NoProfiles),
        None => {
            log.info(SOURCE, "no profile: creating Profile 1");
            first_profile::create(store)?
        }
    };
    profiles.normalize();
    Ok(profiles)
}

/// The profile selected at the start: the first active one, else the first
/// (`ConfigModel.cs:994`).
pub fn initial_profile(profiles: &Profiles) -> Option<&Profile> {
    let mut known = profiles.profiles.iter().filter_map(Listed::known);
    let first = known.clone().next();
    known.find(|profile| profile.active).or(first)
}

/// The profile with this identifier or name; a name is first taken as written.
pub fn find_profile<'a>(profiles: &'a Profiles, wanted: &str) -> Option<&'a Profile> {
    let known = || profiles.profiles.iter().filter_map(Listed::known);
    let by_id = known().find(|p| p.guid.to_string().eq_ignore_ascii_case(wanted));
    let by_name = || known().find(|profile| profile.name == wanted);
    let lower = wanted.to_lowercase();
    let by_any_case = || known().find(|profile| profile.name.to_lowercase() == lower);
    by_id.or_else(by_name).or_else(by_any_case)
}

/// The profile with its elements, ready to be drawn. Damaged elements leave it empty;
/// the program keeps them aside and never writes over them.
pub fn load_scene(
    store: &Store,
    profile: &Profile,
    mode: Mode,
    log: &Log,
) -> Result<Scene, AppError> {
    scene_telling(store, profile, mode, log, &mut Vec::new())
}

/// [`load_scene`], with what the user is to be told.
pub(crate) fn scene_telling(
    store: &Store,
    profile: &Profile,
    mode: Mode,
    log: &Log,
    warnings: &mut Vec<Warning>,
) -> Result<Scene, AppError> {
    let what = format!("the elements of {:?}", profile.name);
    let shown = format!("\"{}\" {ITEMS_FILE}", profile.name);
    let found = match mode {
        Mode::Run => {
            let loaded = store.load_items(&profile.guid)?;
            told(loaded, (&what, &shown), log, warnings)
        }
        Mode::Tool => looked(store.peek_items(&profile.guid)?, &what, log),
    };
    let mut list = found.unwrap_or_default();
    list.normalize();
    Ok(Scene {
        profile: profile.clone(),
        items: list.items.into(),
    })
}
