//! What is done once, before the first host: the folder of the added plugins, what an
//! install left in it and the plugins of the C# program (`PluginMonitor.cs:82-99`).

use std::path::Path;

use ip_plugins::{install_pending_zips, recover_installs};

use super::news::News;
use super::shared::Shared;
use ip_ui::Notice;

/// Finishes what was cut short and installs the archives left in the folder.
fn unpack(shared: &Shared) {
    let external = &shared.places.external;
    for problem in recover_installs(external) {
        let said = format!("{}: {}", problem.path.display(), problem.error);
        shared.tell.warning(&said);
    }
    for (zip, done) in install_pending_zips(external) {
        let name = zip.file_name().unwrap_or_default().to_string_lossy();
        match done {
            Ok(installed) => {
                let said = format!("{} was installed.", installed.folder_name);
                shared.tell.success("Plugin imported", said);
            }
            Err(error) => {
                let why = format!("{name}: {error}");
                shared.tell.error("Plugin not installed", &why);
            }
        }
    }
}

/// Finishes and installs what is in the folder of the added plugins, if it passes.
fn folder(shared: &Shared, notes: &mut Vec<String>) {
    let external = shared.places.external.display().to_string();
    match shared
        .places
        .prepare()
        .and_then(|()| shared.places.may_unpack())
    {
        Ok(()) => unpack(shared),
        Err(why) => {
            let note = format!("The folder of the added plugins, {external}: {why}");
            shared.tell.warning(&note);
            notes.push(note);
        }
    }
}

/// What the user is told of a shared folder that was not of this program.
fn set_aside(aside: &Path) -> String {
    format!(
        "A folder that this program had not made was set aside as {}. The added plugins \
         that were there are not loaded: add each of them again from its ZIP with \
         \"Import Plugin\". The settings of the plugins were there too, also those of the \
         plugins that come with the program: they start again from their defaults. This \
         can happen after the computer is restored from a backup or a disk is replaced.",
        aside.display()
    )
}

pub(super) fn run(shared: &Shared) {
    let mut notes = Vec::new();
    // Before anything there is read, written or run.
    match shared.places.settle() {
        Ok(aside) => {
            notes.extend(aside.as_deref().map(set_aside));
            folder(shared, &mut notes);
        }
        Err(why) => {
            shared.tell.warning(why);
            notes.push(why.clone());
        }
    }
    notes.extend(shared.places.original_note());
    for note in &notes {
        shared
            .tell
            .send(News::Notice(Notice::info("Plugins", note.clone())));
    }
    shared.book().notes = notes;
    shared.read_states();
    shared.refresh();
}
