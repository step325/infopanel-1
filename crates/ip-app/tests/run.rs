//! The program from start to end, with windows made up by the test.

#![allow(clippy::unwrap_used)]

mod common;
mod windows_fake;

use std::fs;
use std::sync::mpsc::channel;
use std::time::Duration;

use common::{DEMO, Scratch, copy_tree, demo_folder, folders, logged};
use ip_app::AppError;
use ip_app::app::{Wiring, run_window};
use ip_app::session::Event;
use ip_model::{Listed, Profile, TargetWindow, read_profiles};
use ip_overlay::{OverlayEvent, Placed};
use ip_platform::Answer;
use windows_fake::{LIMIT, Seen, fake_windows};

fn wiring(scratch: &Scratch) -> Wiring {
    copy_tree(&demo_folder(), &scratch.path().join("data"));
    Wiring {
        folders: folders(scratch),
        demo_sensors: true,
        owns_process: false,
    }
}

fn saved(scratch: &Scratch) -> Profile {
    let bytes = fs::read(scratch.path().join("data/profiles.xml")).unwrap();
    match read_profiles(&bytes).unwrap().profiles.remove(0) {
        Listed::Known(profile) => profile,
        Listed::Opaque(_) => Profile::default(),
    }
}

fn moved() -> OverlayEvent {
    OverlayEvent::Moved(Placed {
        target_window: Some(TargetWindow {
            device_name: Some("A".to_owned()),
            ..TargetWindow::default()
        }),
        window_x: 123,
        window_y: 45,
    })
}

#[test]
fn an_active_profile_is_shown_moved_saved_and_the_last_window_closed_ends_the_program() {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    let logs = wiring.folders.logs.clone();
    let windows = move |seen: Seen| {
        let frame = seen.opened();
        assert_eq!(frame, (DEMO.to_owned(), 640, 360));
        // Pictures load in the background: the failure of one is told when it arrives.
        let started = std::time::Instant::now();
        while !logged(&logs).contains("absent.png") {
            assert!(
                started.elapsed() < LIMIT,
                "the image errors are not in the log"
            );
            seen.take_frame();
        }
        seen.tell(moved());
        seen.tell(OverlayEvent::Closed);
    };
    run_window(&wiring, channel(), fake_windows(windows)).unwrap();
    let profile = saved(&scratch);
    assert_eq!((profile.window_x, profile.window_y), (123, 45));
    assert!(scratch.path().join("data/settings.xml").is_file());
    let log = logged(&wiring.folders.logs);
    assert!(log.contains("Demo"), "{log}");
}

#[test]
fn a_new_size_is_drawn_and_saved_after_a_while_without_ending() {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    let path = scratch.path().join("data/profiles.xml");
    let events = channel();
    let quit = events.0.clone();
    let windows = move |seen: Seen| {
        seen.opened();
        seen.tell(OverlayEvent::Resized {
            width: 320,
            height: 200,
        });
        seen.wait_frame(320, 200);
        // The save follows the last change by half a second.
        let started = std::time::Instant::now();
        while !fs::read_to_string(&path)
            .unwrap()
            .contains("<Width>320</Width>")
        {
            assert!(started.elapsed() < LIMIT);
            std::thread::sleep(Duration::from_millis(20));
        }
        quit.send(Event::Quit).unwrap();
    };
    run_window(&wiring, events, fake_windows(windows)).unwrap();
    assert_eq!(saved(&scratch).height, 200);
}

#[test]
fn a_second_start_asks_the_first_and_leaves() {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    let other = wiring.clone();
    let events = channel();
    let quit = events.0.clone();
    let windows = move |seen: Seen| {
        seen.opened();
        let never = |_: Seen| {};
        let second = run_window(&other, channel(), fake_windows(never)).unwrap_err();
        let shown = AppError::AlreadyRunning {
            answer: Answer::Shown,
            process: Some(std::process::id()),
        };
        assert_eq!(second.to_string(), shown.to_string());
        // The first one shows its windows again.
        seen.opened();
        quit.send(Event::Quit).unwrap();
    };
    run_window(&wiring, events, fake_windows(windows)).unwrap();
}

#[test]
fn without_an_active_profile_nothing_would_ever_show_and_the_program_says_so() {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    let list = scratch.path().join("data/profiles.xml");
    let inactive = fs::read_to_string(&list)
        .unwrap()
        .replace("<Active>true</Active>", "<Active>false</Active>");
    fs::write(list, inactive).unwrap();
    let never = |_: Seen| {};
    let error = run_window(&wiring, channel(), fake_windows(never)).unwrap_err();
    assert!(matches!(error, AppError::NoActiveProfile), "{error}");
}
