//! The handle the rest of the program holds, over a made up window thread.

#![allow(clippy::unwrap_used)]

mod common;

use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::{Frames, id, profile};
use ip_overlay::{Command, OverlayError, Overlays, Ready};

type Seen = Arc<Mutex<Vec<String>>>;

fn name(command: &Command) -> String {
    match command {
        Command::Open(profile, _) => format!("open {}", profile.width),
        Command::Update(profile) => format!("update {}", profile.width),
        Command::Close(id) => format!("close {}", id.as_bytes()[0]),
        Command::Ping(_) => "ping".to_owned(),
        Command::Quit => "quit".to_owned(),
    }
}

/// A thread that writes down the commands, each time it is woken.
fn recording(seen: Seen) -> impl FnOnce(Receiver<Command>, Ready) + Send + 'static {
    move |commands, ready| {
        let (wake, woken) = channel::<()>();
        ready.up(Box::new(move || {
            let _ = wake.send(());
        }));
        while woken.recv().is_ok() {
            for command in commands.try_iter() {
                let quit = matches!(command, Command::Quit);
                seen.lock().unwrap().push(name(&command));
                if quit {
                    return;
                }
            }
        }
    }
}

#[test]
fn the_commands_reach_the_thread_in_order_and_shutdown_waits_for_it() {
    let seen = Seen::default();
    let overlays = Overlays::spawn(recording(seen.clone())).unwrap();
    overlays
        .open(profile(), Box::new(Frames::default()))
        .unwrap();
    overlays.update(profile()).unwrap();
    overlays.close(id(1)).unwrap();
    overlays.shutdown().unwrap();
    let expected = ["open 300", "update 300", "close 1", "quit"];
    assert_eq!(*seen.lock().unwrap(), expected);
}

/// The recording thread takes the command and never answers it.
#[test]
fn a_ping_nobody_answers_is_not_taken_for_an_answer() {
    let seen = Seen::default();
    let overlays = Overlays::spawn(recording(seen.clone())).unwrap();
    assert!(!overlays.answers(Duration::from_millis(200)));
    overlays.shutdown().unwrap();
    assert_eq!(*seen.lock().unwrap(), ["ping", "quit"]);
}

#[test]
fn dropping_the_handle_ends_the_thread_too() {
    let seen = Seen::default();
    drop(Overlays::spawn(recording(seen.clone())).unwrap());
    assert_eq!(*seen.lock().unwrap(), ["quit"]);
}

#[test]
fn a_thread_that_cannot_start_says_why() {
    let failed = Overlays::spawn(|_, ready| ready.failed(OverlayError::Unsupported));
    assert!(matches!(failed, Err(OverlayError::Unsupported)));
    let silent = Overlays::spawn(|_, _| {});
    assert!(matches!(silent, Err(OverlayError::Thread(_))));
}

/// Waits the five seconds of the handle: the thread learns that it is to end.
#[test]
fn a_thread_that_starts_too_late_learns_that_nobody_listens() {
    let (given_up, after) = channel::<()>();
    let (answer, heard) = channel();
    let late = Overlays::spawn(move |_, ready| {
        let _ = after.recv();
        let _ = answer.send(ready.up(Box::new(|| {})));
    });
    assert!(matches!(late, Err(OverlayError::Thread(_))));
    given_up.send(()).unwrap();
    assert!(!heard.recv().unwrap());
}

#[test]
fn a_thread_that_is_gone_refuses_commands() {
    let (over, ended) = channel();
    let overlays = Overlays::spawn(move |commands, ready| {
        ready.up(Box::new(|| {}));
        drop(commands);
        let _ = over.send(());
    })
    .unwrap();
    ended.recv().unwrap();
    assert!(matches!(
        overlays.close(id(1)),
        Err(OverlayError::Thread(_))
    ));
}

#[cfg(not(windows))]
#[test]
fn there_are_no_overlay_windows_outside_windows_yet() {
    let started = Overlays::start(Box::new(common::Heard::default()));
    assert!(matches!(started, Err(OverlayError::Unsupported)));
}
