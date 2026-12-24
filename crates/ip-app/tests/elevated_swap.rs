//! A folder above the data folder swapped for a link between the judgement of its place
//! and the start, while the program waits for the claim: nothing is made or changed where
//! the link leads. The nearest tests are those of `elevated.rs`, where the link is there
//! before the folders are found and the data folder is where `machine` puts it. Symbolic
//! links of Linux.
#![cfg(unix)]
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;
mod windows_fake;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use common::{Scratch, built_programs};
use ip_app::AppError;
use ip_app::app::{Wiring, run_window};
use ip_app::mailbox;
use ip_app::session::Event;
use ip_platform::{AppFolders, Claim, SystemFolders, claim};
use ip_store::{Platform, StoreError};
use windows_fake::{fake_windows, headless};

/// Every file and folder under `folder`, with the bytes of the files.
fn tree(folder: &Path) -> Vec<(PathBuf, Option<Vec<u8>>)> {
    let mut found = Vec::new();
    let mut pending = vec![folder.to_path_buf()];
    while let Some(next) = pending.pop() {
        for entry in fs::read_dir(next).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path.clone());
                found.push((path, None));
            } else {
                let bytes = fs::read(&path).unwrap();
                found.push((path, Some(bytes)));
            }
        }
    }
    found.sort();
    found
}

/// The folders of an elevated program in `root`: `--data-dir` when `asked`, else in
/// `local`, the variable of the user.
fn found(root: &Path, local: &str, asked: Option<&str>) -> AppFolders {
    let system = SystemFolders {
        profile: Some(root.join("user")),
        program_files: vec![root.join("Program Files")],
        windows: Some(root.join("Windows")),
        user: Some("S-1-5-21-1-2-3-1001".into()),
        ..SystemFolders::default()
    };
    let variables = |name: &str| match name {
        "LOCALAPPDATA" => Some(root.join(local).into()),
        "ProgramData" => Some(root.join("all").into()),
        _ => None,
    };
    let program = root.join("program/infopanel-rs.exe");
    let asked = asked.map(|data| root.join(data));
    let found = AppFolders::find(Platform::Windows, variables, &program, asked, &system);
    let mut folders = found.unwrap();
    folders.program = built_programs();
    folders
}

/// The whole program, asked to end once its windows are there and `open` has run.
fn run(folders: AppFolders, open: impl FnOnce() + Send + 'static) -> Result<(), AppError> {
    let events = mailbox();
    let quit = events.0.clone();
    let windows = fake_windows(move |_| {
        open();
        quit.send(Event::Quit).unwrap_or_default();
    });
    let wiring = Wiring {
        folders,
        demo_sensors: true,
        hardware: std::sync::Arc::new(common::Bench::default()),
        plugins: std::sync::Arc::new(ip_app::SystemPlugins),
        shell: std::sync::Arc::new(common::NoShell),
        startup: None,
        owns_process: false,
    };
    run_window(&wiring, events, windows, headless)
}

/// Starts while another holds the claim, and swaps `user/evil` for a link to `target`
/// before it is given up.
fn swapped(root: &Path, folders: AppFolders, target: &str) {
    let data = folders.data.clone();
    let target = root.join(target);
    let Claim::First(held) = claim(&data).unwrap() else {
        panic!("claimed by another");
    };
    let (evil, old, to) = (
        root.join("user/evil"),
        root.join("user/old"),
        target.clone(),
    );
    let before = tree(&target);
    let swap = thread::spawn(move || {
        thread::sleep(Duration::from_secs(1));
        fs::rename(&evil, old).unwrap();
        symlink(to, evil).unwrap();
        drop(held);
    });
    let ran = run(folders, || {});
    swap.join().unwrap();
    match ran {
        Err(AppError::Store(StoreError::LinkInTheWay(at))) => assert_eq!(at, data),
        other => panic!("{other:?}: {:?}", tree(&target)),
    }
    assert_eq!(tree(&target), before, "changed through the link");
}

#[test]
fn a_folder_swapped_while_the_claim_is_waited_for_stops_the_start() {
    let scratch = Scratch::new();
    let root = scratch.path();
    fs::create_dir_all(root.join("user/evil/data")).unwrap();
    fs::create_dir_all(root.join("Program Files/App/data")).unwrap();
    fs::write(root.join("Program Files/App/data.pid"), "important").unwrap();
    let folders = found(root, "local", Some("user/evil/data"));
    swapped(root, folders, "Program Files/App");
}

/// Without `--data-dir`, and with a data folder not made yet.
#[test]
fn nothing_is_made_where_the_variable_of_the_user_is_swapped_to_lead() {
    let scratch = Scratch::new();
    let root = scratch.path();
    fs::create_dir_all(root.join("user/evil")).unwrap();
    fs::create_dir_all(root.join("Windows/System32")).unwrap();
    let folders = found(root, "user/evil/cng.sys", None);
    swapped(root, folders, "Windows/System32");
}

#[test]
fn the_number_of_the_process_is_beside_the_data_folder_while_the_program_runs() {
    let scratch = Scratch::new();
    let root = scratch.path();
    fs::create_dir_all(root.join("user/evil/data")).unwrap();
    let folders = found(root, "local", Some("user/evil/data"));
    let beside = root.join("user/evil/data.pid");
    fs::write(&beside, "1").unwrap();
    let (tell, told) = std::sync::mpsc::channel();
    let at = beside.clone();
    let read = move || {
        tell.send(fs::read_to_string(at).unwrap_or_default())
            .unwrap_or_default()
    };
    run(folders, read).unwrap();
    assert_eq!(told.recv().unwrap(), std::process::id().to_string());
    assert!(!beside.exists());
}
