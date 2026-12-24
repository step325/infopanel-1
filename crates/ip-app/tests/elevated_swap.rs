//! A folder above the data folder swapped for a link between the judgement of its place
//! and the start, while the program waits for the claim. The nearest tests are those of
//! `elevated.rs`, where the link is there before the folders are found and the data
//! folder is where `machine` puts it. Symbolic links of Linux.

#![cfg(unix)]
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;
mod windows_fake;

use std::fs;
use std::os::unix::fs::symlink;
use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

use common::{Scratch, built_programs, files};
use ip_app::AppError;
use ip_app::app::{Wiring, run_window};
use ip_app::session::Event;
use ip_platform::{AppFolders, Claim, SystemFolders, claim};
use ip_store::{Platform, StoreError};
use windows_fake::fake_windows;

#[test]
fn a_folder_swapped_while_the_claim_is_waited_for_stops_the_start() {
    let scratch = Scratch::new();
    let root = scratch.path().to_path_buf();
    let data = root.join("user/evil/data");
    let target = root.join("Program Files/App");
    fs::create_dir_all(&data).unwrap();
    fs::create_dir_all(target.join("data")).unwrap();
    let system = SystemFolders {
        profile: Some(root.join("user")),
        program_files: vec![root.join("Program Files")],
        windows: Some(root.join("Windows")),
        ..SystemFolders::default()
    };
    let variables = |name: &str| match name {
        "LOCALAPPDATA" => Some(root.join("local").into()),
        "ProgramData" => Some(root.join("all").into()),
        _ => None,
    };
    let program = root.join("program/infopanel-rs.exe");
    let asked = Some(data.clone());
    let found = AppFolders::find(Platform::Windows, variables, &program, asked, &system);
    let mut folders = found.unwrap();
    folders.program = built_programs();

    let Claim::First(held) = claim(&data).unwrap() else {
        panic!("claimed by another");
    };
    let (evil, old, to) = (
        root.join("user/evil"),
        root.join("user/old"),
        target.clone(),
    );
    let swap = thread::spawn(move || {
        thread::sleep(Duration::from_secs(1));
        fs::rename(&evil, old).unwrap();
        symlink(to, evil).unwrap();
        drop(held);
    });
    let events = channel();
    let quit = events.0.clone();
    let windows = fake_windows(move |_| drop(quit.send(Event::Quit)));
    let wiring = Wiring {
        folders,
        demo_sensors: true,
        owns_process: false,
    };
    let ran = run_window(&wiring, events, windows);
    swap.join().unwrap();

    match ran {
        Err(AppError::Store(StoreError::LinkInTheWay(at))) => assert_eq!(at, data),
        other => panic!("{other:?}: {:?}", files(&target)),
    }
    assert!(files(&target.join("data")).is_empty(), "written through");
}
