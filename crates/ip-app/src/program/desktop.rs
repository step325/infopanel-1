//! The windows of the system to choose files and folders, and opening what the user
//! asks to see.

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

use super::Program;
use super::online::Answer;
use crate::app::Wiring;
use crate::logging::Log;
use crate::startup;

/// What is said of a choice on a server or on a device.
const NOT_LOCAL: &str = "Only files and folders of this computer can be chosen.";

/// What is said of a file, named by a plugin, on a server or on a device.
const NOT_OPENED: &str = "A file on a server or a device is not opened.";

/// What is said of a file that only an elevated editor can save.
const SAVED_BY_ADMINISTRATORS: &str = "This file is with the added plugins, which only \
    administrators change: to save it, open it with an editor run as administrator.";

/// The choices of the user: the windows of Windows, none elsewhere; the tests answer in
/// their place.
pub(super) trait Dialogs {
    fn file(&mut self, extensions: &[&str]) -> Option<PathBuf>;
    fn files(&mut self, extensions: &[&str]) -> Vec<PathBuf>;
    fn folder(&mut self) -> Option<PathBuf>;
}

/// The windows of `shown`, each followed by `back`.
struct Returning<D> {
    shown: D,
    back: Box<dyn FnMut()>,
}

impl<D: Dialogs> Dialogs for Returning<D> {
    fn file(&mut self, extensions: &[&str]) -> Option<PathBuf> {
        let chosen = self.shown.file(extensions);
        (self.back)();
        chosen
    }

    fn files(&mut self, extensions: &[&str]) -> Vec<PathBuf> {
        let chosen = self.shown.files(extensions);
        (self.back)();
        chosen
    }

    fn folder(&mut self) -> Option<PathBuf> {
        let chosen = self.shown.folder();
        (self.back)();
        chosen
    }
}

/// Those of the system.
struct System;

/// Those of the system, after each of which the process works in the folder of the
/// program again: rfd, for a folder and for several files, replaces the options of the
/// window of Windows and loses `FOS_NOCHANGEDIR`, so that the choice of the user can
/// become the current folder. None for a program of a test, which moves nowhere.
pub(super) fn system(wiring: &Wiring, log: &Log) -> Box<dyn Dialogs> {
    let program = wiring.owns_process.then(|| wiring.folders.program.clone());
    let log = log.clone();
    let back = move || {
        if let Some(program) = &program {
            startup::work_beside(program, &log);
        }
    };
    Box::new(Returning {
        shown: System,
        back: Box::new(back),
    })
}

#[cfg(windows)]
fn dialog(extensions: &[&str]) -> rfd::FileDialog {
    rfd::FileDialog::new().add_filter("Files", extensions)
}

#[cfg(windows)]
impl Dialogs for System {
    fn file(&mut self, extensions: &[&str]) -> Option<PathBuf> {
        dialog(extensions).pick_file()
    }

    fn files(&mut self, extensions: &[&str]) -> Vec<PathBuf> {
        dialog(extensions).pick_files().unwrap_or_default()
    }

    fn folder(&mut self) -> Option<PathBuf> {
        rfd::FileDialog::new().pick_folder()
    }
}

#[cfg(not(windows))]
impl Dialogs for System {
    fn file(&mut self, _: &[&str]) -> Option<PathBuf> {
        None
    }

    fn files(&mut self, _: &[&str]) -> Vec<PathBuf> {
        Vec::new()
    }

    fn folder(&mut self) -> Option<PathBuf> {
        None
    }
}

/// Whether a choice may be taken: the elevated program reads and writes there.
fn local(path: &Path) -> bool {
    path.to_str()
        .is_some_and(|path| !ip_paths::is_remote_or_device(path))
}

impl Program {
    /// Leaves out what is not of this computer, and says so.
    pub(super) fn accepted(&mut self, mut chosen: Vec<PathBuf>) -> Vec<PathBuf> {
        let before = chosen.len();
        chosen.retain(|path| local(path));
        if chosen.len() < before {
            let refused = Answer::Failed("Not taken", NOT_LOCAL.to_owned());
            self.reply().send(refused);
        }
        chosen
    }

    /// Opens a file that something else than the program names, as a plugin does.
    pub(super) fn open_named(&mut self, path: &Path) {
        if !local(path) {
            let refused = Answer::Failed("Not opened", NOT_OPENED.to_owned());
            return self.reply().send(refused);
        }
        if self.plugins.protects(path) {
            let said = Answer::Told("Open Config File", SAVED_BY_ADMINISTRATORS);
            self.reply().send(said);
        }
        self.open_target(path.to_string_lossy().into_owned());
    }

    /// Opens a folder, a file or an address. The system may be slow to answer.
    pub(super) fn open_target(&self, target: String) {
        self.reply().after(move || {
            let failed = ip_platform::open_in_system(&target).err();
            failed.map(|error| Answer::Failed("Not opened", error.to_string()))
        });
    }
}
