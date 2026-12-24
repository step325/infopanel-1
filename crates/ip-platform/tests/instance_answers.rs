//! What a second start is told when the program that runs does not simply answer: it
//! is hung, it is ending, its window cannot be shown or it cannot be asked at all.

#![allow(clippy::unwrap_used, clippy::panic)]

mod claim;

use std::process::{Command, Stdio};
use std::sync::mpsc::channel;
use std::thread;
use std::time::{Duration, Instant};

use claim::{Data, QUIET, SOON, first, listen, second};
use ip_platform::{Answer, Claim, claim_within};

#[test]
fn a_first_that_does_not_listen_is_reported_with_its_process_after_the_wait() {
    let data = Data::new("silent");
    let _running = first(&data);
    let at = Instant::now();
    let silent = (Answer::Silent, Some(std::process::id()));
    assert_eq!(second(&data, QUIET), silent);
    assert!(at.elapsed() >= QUIET, "it gave the first the time");
}

#[test]
fn a_start_waits_for_a_first_that_is_not_listening_yet() {
    let data = Data::new("late");
    let mut running = first(&data);
    thread::scope(|scope| {
        let waiting = scope.spawn(|| second(&data, SOON).0);
        thread::sleep(QUIET);
        let _shown = listen(&mut running);
        assert_eq!(waiting.join().unwrap(), Answer::Shown);
    });
}

#[test]
fn a_start_takes_over_when_the_first_ends_while_it_waits() {
    let data = Data::new("ending");
    let running = first(&data);
    thread::scope(|scope| {
        let waiting = scope.spawn(|| claim_within(&data.folder(), SOON).unwrap());
        thread::sleep(QUIET);
        drop(running);
        let found = waiting.join().unwrap();
        assert!(matches!(found, Claim::First(_)), "{found:?}");
    });
}

#[test]
fn the_answer_to_an_earlier_start_is_not_taken_for_the_next() {
    let data = Data::new("earlier");
    let mut running = first(&data);
    let mut calls = 0;
    running
        .on_show(move || {
            calls += 1;
            if calls > 1 {
                thread::sleep(QUIET * 3);
            }
            true
        })
        .unwrap();
    assert_eq!(second(&data, SOON).0, Answer::Shown);
    assert_eq!(second(&data, QUIET).0, Answer::Silent);
}

#[test]
fn a_show_that_panics_or_could_not_is_not_an_answer_and_leaves_the_listener_at_work() {
    let data = Data::new("panics");
    let mut running = first(&data);
    let mut calls = 0;
    running
        .on_show(move || {
            calls += 1;
            assert!(calls > 1, "a failing show");
            calls > 2
        })
        .unwrap();
    assert_eq!(second(&data, QUIET).0, Answer::Silent);
    assert_eq!(second(&data, QUIET).0, Answer::Silent);
    assert_eq!(second(&data, SOON).0, Answer::Shown);
    assert!(running.listening());
}

#[test]
fn dropping_the_claim_gives_it_up_even_while_show_does_not_return() {
    let data = Data::new("stuck");
    let mut running = first(&data);
    let (entered, inside) = channel();
    let (release, released) = channel::<()>();
    running
        .on_show(move || {
            let _ = entered.send(());
            let _ = released.recv();
            true
        })
        .unwrap();
    assert_eq!(second(&data, QUIET).0, Answer::Silent);
    inside.recv_timeout(SOON).unwrap();
    let at = Instant::now();
    drop(running);
    assert!(at.elapsed() < Duration::from_secs(5), "{:?}", at.elapsed());
    first(&data);
    drop(release);
}

/// Without Windows the request is a file: a folder in its place cannot be written. On
/// Windows the case is a program with more rights, which a test cannot make.
#[cfg(not(windows))]
#[test]
fn a_first_that_cannot_be_asked_is_told_apart() {
    let data = Data::new("unreachable");
    std::fs::create_dir(data.0.join("data.show")).unwrap();
    let _running = first(&data);
    let unreachable = (Answer::Unreachable, Some(std::process::id()));
    assert_eq!(second(&data, SOON), unreachable);
}

/// A wait that does not fit the clock is a long one, not a panic.
#[test]
fn an_endless_wait_is_taken_for_a_long_one() {
    let data = Data::new("endless");
    let found = claim_within(&data.folder(), Duration::MAX).unwrap();
    assert!(matches!(found, Claim::First(_)), "{found:?}");
}

/// Not a test: another process of this program, asleep, for the one below.
#[test]
#[ignore = "a process for another test to name"]
fn sleeps_until_ended() {
    thread::sleep(Duration::from_secs(30));
}

/// The program that was asked ends and another takes its place while a start waits: the
/// new one has not seen the request, so it is made again. Here the change is only the
/// recorded process number, which is how the waiting start learns of it.
#[test]
fn a_start_asks_again_when_another_program_takes_the_place() {
    let data = Data::new("replaced");
    let mut running = first(&data);
    let (asked, requests) = channel();
    let mut calls = 0;
    running
        .on_show(move || {
            calls += 1;
            let _ = asked.send(());
            // The first request is lost, as with a program that ends before showing.
            calls > 1
        })
        .unwrap();
    thread::scope(|scope| {
        let waiting = scope.spawn(|| second(&data, SOON));
        requests.recv_timeout(SOON).unwrap();
        assert!(requests.recv_timeout(QUIET).is_err(), "one request so far");
        let mut other = Command::new(std::env::current_exe().unwrap())
            .args(["sleeps_until_ended", "--exact", "--ignored"])
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        std::fs::write(data.0.join("data.pid"), other.id().to_string()).unwrap();
        assert_eq!(waiting.join().unwrap(), (Answer::Shown, Some(other.id())));
        other.kill().unwrap();
        other.wait().unwrap();
    });
}

/// A program that is closing does not answer that it showed its window, even when `show`
/// says it did while the claim is being given up. Without Windows the answer is a file,
/// so it can be looked for.
#[cfg(not(windows))]
#[test]
fn a_program_that_is_closing_does_not_answer_shown() {
    let data = Data::new("closing");
    let mut running = first(&data);
    let (entered, inside) = channel();
    let (release, released) = channel::<()>();
    running
        .on_show(move || {
            let _ = entered.send(());
            let _ = released.recv();
            true
        })
        .unwrap();
    assert_eq!(second(&data, QUIET).0, Answer::Silent);
    inside.recv_timeout(SOON).unwrap();
    thread::scope(|scope| {
        scope.spawn(move || {
            thread::sleep(QUIET);
            drop(release);
        });
        drop(running);
    });
    assert!(!data.0.join("data.shown").exists(), "answered while ending");
}
