//! The data folder at the start: folders, first run, settings, profiles and elements.
//! The folder of the C# program is only ever read, and copied at the first start.

mod first_profile;

use std::path::Path;
use std::time::Duration;

use ip_model::{Listed, Profile, Profiles, Settings};
use ip_platform::AppFolders;
use ip_store::{
    DataDir, FirstRun, Loaded, Peeked, Store, first_run, fresh_settings, migrate_settings,
};

use crate::AppError;
use crate::logging::Log;
pub use crate::scenes::Scene;

const SOURCE: &str = "startup";
/// How long what was pruned stays in the trash (`PIANO.md`).
const TRASH_AGE: Duration = Duration::from_secs(7 * 24 * 60 * 60);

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
    let mut folders = AppFolders::from_environment()?;
    if let Some(data) = data_dir {
        let data = std::path::absolute(data)?;
        folders.logs = data.join("logs");
        folders.plugins = data.join("plugins");
        folders.data = data;
    }
    Ok(folders)
}

/// The store of the data folder, first filled with a copy of that of the C# program if
/// it does not exist. To be called before anything is written there, logs included.
pub fn open_store(folders: &AppFolders) -> Result<(Store, FirstRun), AppError> {
    let data = DataDir::new(folders.data.clone());
    let first = first_run(&data, &folders.original)?;
    Ok((Store::new(data), first))
}

/// Removes what an interrupted save left and the old trash. Only for the one instance.
pub(crate) fn tidy(store: &Store, log: &Log) {
    match store.remove_leftovers() {
        Ok(0) => {}
        Ok(removed) => log.info(SOURCE, &format!("{removed} leftover files removed")),
        Err(error) => log.warning(SOURCE, &format!("leftover files not removed: {error}")),
    }
    if let Err(error) = store.empty_trash(TRASH_AGE) {
        log.warning(SOURCE, &format!("old trash not removed: {error}"));
    }
}

/// What was read, telling the log when it did not come whole from its file.
fn told<T>(loaded: Loaded<T>, what: &str, log: &Log) -> Option<T> {
    match &loaded {
        Loaded::Restored { damaged, .. } => {
            let kept = damaged.as_deref().map_or_else(String::new, |path| {
                format!(", the damaged file is {}", path.display())
            });
            log.warning(SOURCE, &format!("{what} restored from its backup{kept}"));
        }
        Loaded::Damaged { aside, damage } => {
            let aside = aside.display();
            log.warning(
                SOURCE,
                &format!("{what} is damaged ({damage:?}), kept in {aside}"),
            );
        }
        Loaded::Missing | Loaded::Read(_) => {}
    }
    loaded.value()
}

/// The same for a command, which leaves every file where it is.
fn looked<T>(peeked: Peeked<T>, what: &str, log: &Log) -> Option<T> {
    match peeked {
        Peeked::Read(value) => Some(value),
        Peeked::Backup(value) => {
            log.warning(SOURCE, &format!("{what} read from its backup"));
            Some(value)
        }
        Peeked::Damaged(damage) => {
            log.warning(SOURCE, &format!("{what} is damaged ({damage:?})"));
            None
        }
        Peeked::Missing => None,
    }
}

/// `settings.xml`; without a usable one, the settings of a new installation.
pub fn load_settings(store: &Store, mode: Mode, log: &Log) -> Result<Settings, AppError> {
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
    let Some(mut settings) = told(loaded, "settings.xml", log) else {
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
    Ok(settings)
}

/// `profiles.xml`. Without a usable one the program creates "Profile 1" and a command
/// fails.
pub fn load_profiles(store: &Store, mode: Mode, log: &Log) -> Result<Profiles, AppError> {
    let found = match mode {
        Mode::Run => told(store.load_profiles()?, "profiles.xml", log),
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
    let what = format!("the elements of {:?}", profile.name);
    let found = match mode {
        Mode::Run => told(store.load_items(&profile.guid)?, &what, log),
        Mode::Tool => looked(store.peek_items(&profile.guid)?, &what, log),
    };
    let mut list = found.unwrap_or_default();
    list.normalize();
    Ok(Scene {
        profile: profile.clone(),
        items: list.items.into(),
    })
}
