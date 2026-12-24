//! A file of the data folder of the elevated program that is a link to a file of others:
//! nothing of what it holds reaches the log or the data folder. The nearest tests are
//! those of `elevated.rs`, where the links are met by what writes. Symbolic links of
//! Linux.

#![cfg(unix)]
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;
mod elevated_machine;
mod windows_fake;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

use elevated_machine::{Machine, machine};
use ip_app::AppError;
use ip_app::logging::Log;
use ip_app::startup::{Mode, load_settings, open_store};
use ip_model::{Listed, Profile, Profiles};
use ip_store::{DataDir, Store, StoreError, fresh_settings};

/// The files of another user.
fn theirs(machine: &Machine) -> Store {
    let folder = machine.scratch.path().join("theirs");
    fs::create_dir_all(&folder).unwrap();
    Store::new(DataDir::new(folder))
}

/// Puts a link to `to` in the place of `name`, and gives where it stands.
fn lead(machine: &Machine, name: &str, to: PathBuf) -> PathBuf {
    let at = machine.data(name);
    drop(fs::remove_file(&at));
    symlink(to, &at).unwrap();
    at
}

fn refused_at<T: std::fmt::Debug>(result: Result<T, AppError>, at: &std::path::Path) {
    match result {
        Err(AppError::Store(StoreError::LinkInTheWay(found))) => assert_eq!(found, at),
        other => panic!("{other:?}"),
    }
}

fn not_told(machine: &Machine, secret: &str) {
    let text = common::logged(&machine.folders.logs);
    assert!(!text.contains(secret), "{text}");
}

#[test]
fn the_names_of_the_profiles_of_another_do_not_reach_the_log() {
    let machine = machine();
    let theirs = theirs(&machine);
    let profile = Profile {
        name: "Their Secret".to_owned(),
        active: true,
        width: 100,
        height: 50,
        ..Profile::default()
    };
    let list = Profiles {
        profiles: vec![Listed::Known(profile)],
        ..Profiles::default()
    };
    theirs.save_profiles(&list).unwrap();
    let at = lead(&machine, "profiles.xml", theirs.dir().profile_list());
    refused_at(machine.run(), &at);
    not_told(&machine, "Their Secret");
}

/// Read, it would be saved again once the link is taken away.
#[test]
fn the_settings_of_another_are_not_loaded() {
    let machine = machine();
    let theirs = theirs(&machine);
    theirs.save_settings(&fresh_settings()).unwrap();
    let at = lead(&machine, "settings.xml", theirs.dir().settings());
    let (store, _) = open_store(&machine.folders).unwrap();
    refused_at(load_settings(&store, Mode::Run, &Log::silent()), &at);
    refused_at(load_settings(&store, Mode::Tool, &Log::silent()), &at);
}

#[test]
fn a_command_tells_nothing_of_a_file_read_in_the_place_of_the_settings() {
    let machine = machine();
    let other = machine.scratch.path().join("unattend.xml");
    fs::write(&other, "<unattend />").unwrap();
    let at = lead(&machine, "settings.xml", other);
    fs::create_dir_all(&machine.folders.logs).unwrap();
    let png = machine.scratch.path().join("out.png");
    let done = ip_app::tools::render_once(&machine.wiring(), "Mine", &png, &mut Vec::new());
    refused_at(done, &at);
    not_told(&machine, "unattend");
}
