//! A second start while the first cannot show its windows: the nearest test is
//! `run.rs`, where the first is running and answers.

#![allow(clippy::unwrap_used)]

mod common;
mod windows_fake;

use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

use common::{Scratch, wiring};
use ip_app::AppError;
use ip_app::app::run_window;
use ip_app::mailbox;
use ip_app::session::Event;
use ip_platform::Answer;
use windows_fake::{Seen, fake_windows, headless};

/// The start of the windows fails after `stall`: the program was never seen.
#[test]
fn a_first_stuck_in_its_start_is_not_said_to_have_shown_its_windows() {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    let other = wiring.clone();
    let (starting, started) = channel();
    let first = thread::spawn(move || {
        run_window(
            &wiring,
            mailbox(),
            |_| {
                starting.send(()).unwrap();
                thread::sleep(Duration::from_secs(8));
                Err(ip_overlay::OverlayError::Thread("did not start"))
            },
            headless,
        )
    });
    started.recv().unwrap();
    let never = |_: Seen| {};
    let second = run_window(&other, mailbox(), fake_windows(never), headless).unwrap_err();
    assert!(
        matches!(
            second,
            AppError::AlreadyRunning {
                answer: Answer::Silent,
                ..
            }
        ),
        "{second}"
    );
    assert!(first.join().unwrap().is_err());
}

/// The first is ending, with windows that take a while to close.
#[test]
fn a_second_start_during_the_end_of_the_first_takes_its_place() {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    let other = wiring.clone();
    let events = mailbox();
    let quit = events.0.clone();
    let (ending, ended) = channel();
    let windows = move |seen: Seen| {
        seen.opened();
        quit.send(Event::Quit).unwrap();
        // The window thread is now busy and ends late.
        ending.send(()).unwrap();
    };
    let slow = fake_windows(windows);
    let first = thread::spawn(move || {
        windows_fake::slow_to_end(Duration::from_secs(3));
        run_window(&wiring, events, slow, headless)
    });
    ended.recv().unwrap();
    // Time for the program to take the request to end.
    thread::sleep(Duration::from_millis(300));
    let events = mailbox();
    let quit = events.0.clone();
    let windows = move |seen: Seen| {
        seen.opened();
        quit.send(Event::Quit).unwrap();
    };
    run_window(&other, events, fake_windows(windows), headless).unwrap();
    first.join().unwrap().unwrap();
}

/// Nobody after the program is to read its number: it may name any process by then.
#[test]
fn the_number_of_the_process_is_beside_the_data_folder_only_while_it_runs() {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    let number = scratch.path().join("data.pid");
    windows_fake::play(&wiring, |_, seen| {
        seen.opened();
        let written = std::fs::read_to_string(&number).unwrap();
        assert_eq!(written, std::process::id().to_string());
    });
    assert!(!number.exists(), "left behind");
}

/// The main thread answers, the thread of the windows does not.
#[test]
fn a_first_whose_window_thread_is_stuck_is_not_said_to_have_shown_its_windows() {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    let other = wiring.clone();
    let events = mailbox();
    let quit = events.0.clone();
    let windows = move |seen: Seen| {
        seen.opened();
        seen.go_deaf();
        let never = |_: Seen| {};
        let second = run_window(&other, mailbox(), fake_windows(never), headless);
        quit.send(Event::Quit).unwrap();
        let said = second.unwrap_err().to_string();
        assert!(said.contains("does not answer"), "{said}");
        std::fs::write(other.folders.data.join("asked"), said).unwrap();
    };
    let data = wiring.folders.data.clone();
    run_window(&wiring, events, fake_windows(windows), headless).unwrap();
    // Written by the script once its assertion held.
    let asked = data.join("asked");
    let started = std::time::Instant::now();
    while !asked.is_file() {
        assert!(
            started.elapsed() < windows_fake::LIMIT,
            "see the panic above"
        );
        thread::sleep(Duration::from_millis(20));
    }
}
