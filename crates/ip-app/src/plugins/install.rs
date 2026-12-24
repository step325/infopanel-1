//! Adding, updating and removing the plugins of the user, one at a time.

use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use ip_plugins::{
    CatalogError, Installed, OpenedArchive, PluginPackage, RegistryEntry, Release,
    installed_package, uninstall_plugin,
};
use ip_ui::{Notice, PluginReplacement};

use super::news::News;
use super::shared::Shared;

fn installed(shared: &Shared, title: &str, done: &Installed) {
    let name = &done.folder_name;
    shared.tell.success(title, format!("{name} was installed."));
    if let Some(version) = done.newer_runtime {
        let why =
            format!("{name} needs .NET {version}, newer than the plugin host: it may not load.");
        shared.tell.send(News::Notice(Notice::info("Plugins", why)));
    }
}

/// Marks a folder busy and stops its host, so that its files are free.
fn take(shared: &Shared, packages: &[PluginPackage]) -> Result<(), String> {
    for package in packages {
        let key = &package.state_key;
        shared.book().busy.insert(key.clone());
        shared.tell.changed();
        shared.leave(key)?;
    }
    Ok(())
}

/// The added plugins whose folder is one of `names`.
fn added(shared: &Shared, names: &[&str]) -> Vec<PluginPackage> {
    let external = &shared.places.external;
    let book = shared.book();
    let found = book.packages.iter().filter(|package| {
        let name = &package.folder_name;
        package.folder.parent() == Some(external.as_path())
            && names.iter().any(|wanted| wanted.eq_ignore_ascii_case(name))
    });
    found.cloned().collect()
}

/// Done with the folders: they are read again and their hosts started.
fn give_back(shared: &Shared) {
    shared.book().busy.clear();
    shared.refresh();
}

/// The archive the user chose, opened once: what is judged is what gets installed.
fn opened(zip: &Path) -> Result<OpenedArchive<BufReader<File>>, String> {
    let file = File::open(zip).map_err(|error| error.to_string())?;
    let stem = zip.file_stem().and_then(|stem| stem.to_str());
    OpenedArchive::new(BufReader::new(file), stem).map_err(|error| error.to_string())
}

fn imported(shared: &Shared, zip: &Path) -> Result<Installed, String> {
    let archive = opened(zip)?;
    let name = archive.folder_name().to_owned();
    shared.places.may_write(&[&name])?;
    take(shared, &added(shared, &[&name]))?;
    let done = archive.install(&shared.places.external, &[&name]);
    done.map_err(|error| error.to_string())
}

/// Installs the archive the user chose.
pub(super) fn import(shared: &Shared, zip: &Path) {
    match imported(shared, zip) {
        Ok(done) => installed(shared, "Plugin imported", &done),
        Err(why) => {
            let why = format!("The plugin was not imported: {why}");
            shared.tell.error("Import Plugin", &why);
        }
    }
    give_back(shared);
}

/// The folders an install of `entry` may write in.
fn targets(shared: &Shared, entry: &RegistryEntry, replace: Option<&str>) -> Vec<String> {
    let found = installed_package(entry, &shared.book().packages).map(|p| p.folder_name.clone());
    let mut names = vec![entry.repo_name().to_owned()];
    names.extend(found);
    names.extend(replace.map(str::to_owned));
    names
}

/// Downloads first: the folder the archive installs is judged, with those the plugin of
/// the registry has here, before anything in them is read; their hosts are stopped only
/// after the user has agreed, where they are to be asked.
fn downloaded(
    shared: &Shared,
    entry: &RegistryEntry,
    release: &Release,
    replace: Option<&str>,
) -> Result<Installed, CatalogError> {
    let download = shared.catalog.download(entry, release)?;
    let mut names = targets(shared, entry, replace);
    names.push(download.folder_name().to_owned());
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let refused =
        |why: String| CatalogError::from(ip_plugins::InstallError::Io(std::io::Error::other(why)));
    shared.places.may_write(&names).map_err(refused)?;
    download.check_others(entry, &shared.places.external, replace)?;
    take(shared, &added(shared, &names)).map_err(refused)?;
    download.install(entry, &shared.places.external, replace, &names)
}

/// Installs a release of the catalogue, or asks before writing over another plugin.
pub(super) fn install(
    shared: &Shared,
    entry: RegistryEntry,
    release: Release,
    replace: Option<&str>,
) {
    let done = downloaded(shared, &entry, &release, replace);
    give_back(shared);
    let repo = entry.repo.clone();
    match done {
        Ok(done) => installed(shared, "Plugin installed", &done),
        Err(CatalogError::OtherPlugin { folder, hub }) => {
            let asked = PluginReplacement {
                entry,
                release,
                folder,
                hub,
            };
            return shared.tell.send(News::Replace(Box::new(asked)));
        }
        Err(error) => shared
            .tell
            .error("Plugin not installed", &error.to_string()),
    }
    shared.tell.send(News::Installed(repo));
}

fn removed(shared: &Shared, package: &PluginPackage) -> Result<(), String> {
    shared.places.may_remove(&package.folder)?;
    take(shared, std::slice::from_ref(package))?;
    let done = uninstall_plugin(&shared.places.external, package);
    done.map_err(|error| error.to_string())
}

/// Deletes the folder of an added plugin.
pub(super) fn uninstall(shared: &Shared, key: &str) {
    let Some(package) = shared.package(key) else {
        return;
    };
    match removed(shared, &package) {
        Ok(()) => {
            shared.save_state(key, true);
            let said = format!("{} was removed.", package.display_name());
            shared.tell.success("Plugin removed", said);
        }
        Err(why) => shared.tell.error("Plugin not removed", &why),
    }
    give_back(shared);
}
