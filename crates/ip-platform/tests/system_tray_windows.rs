//! The system thread against a taskbar that is slow to answer, as Explorer at logon, or
//! that starts anew while it is asked something. A made up taskbar under Wine: this says
//! what the thread does, not what real Windows does.

#![cfg(windows)]
#![allow(unsafe_code, clippy::unwrap_used, clippy::panic)]

mod fake_tray;

use std::panic;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::{Duration, Instant};

use ip_platform::{
    Hotkey, HotkeyAction, StopwatchAction, SystemEvent, SystemOptions, SystemThread,
};
use windows_sys::Win32::UI::Shell::{NIM_ADD, NIM_DELETE, NIM_MODIFY};

const SOON: Duration = Duration::from_secs(20);
/// Longer than `SystemThread::start` waits for its thread.
const STALL: Duration = Duration::from_secs(8);
/// Longer than the wait before the icon is tried again.
const AFTER_A_RETRY: Duration = Duration::from_secs(3);
const ADD: usize = NIM_ADD as usize;
const DELETE: usize = NIM_DELETE as usize;
const MODIFY: usize = NIM_MODIFY as usize;

static PANICS: AtomicUsize = AtomicUsize::new(0);

fn wait_for(what: impl Fn() -> bool) -> bool {
    let at = Instant::now();
    while !what() && at.elapsed() < SOON {
        thread::sleep(Duration::from_millis(20));
    }
    what()
}

fn count_panics() {
    let report = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        PANICS.fetch_add(1, Ordering::SeqCst);
        report(info);
    }));
}

/// One test: there is one taskbar and one system window.
#[test]
fn a_slow_or_restarting_taskbar_is_survived() {
    count_panics();
    fake_tray::start();
    fake_tray::stall_next(STALL);

    let (sender, events) = channel();
    let listener = Box::new(move |event| sender.send(event).unwrap());
    let system = SystemThread::start(SystemOptions::default(), listener).unwrap();
    assert!(!system.has_icon(), "the taskbar has not answered yet");
    let hotkey = Hotkey {
        modifiers: 0x4007,
        virtual_key: 0x79,
        action: HotkeyAction::Stopwatch(StopwatchAction::Start),
    };
    system.set_hotkeys(vec![hotkey]).unwrap();
    let shown = SystemEvent::IconShown(true);
    assert_eq!(events.recv_timeout(SOON).unwrap(), shown);
    let registered = SystemEvent::HotkeysRegistered(Vec::new());
    assert_eq!(events.recv_timeout(SOON).unwrap(), registered);
    assert!(wait_for(|| system.has_icon()), "the icon comes after");
    // Nothing to delete before the first time: one call less to a slow taskbar.
    assert_eq!(fake_tray::seen(), [ADD]);

    fake_tray::forget();
    fake_tray::restart_during(NIM_ADD);
    fake_tray::announce();
    assert_eq!(PANICS.load(Ordering::SeqCst), 0);
    assert_eq!(fake_tray::seen(), [DELETE, ADD, DELETE, ADD]);
    assert!(system.has_icon());

    fake_tray::forget();
    fake_tray::restart_during(NIM_MODIFY);
    system.notify("title", "text").unwrap();
    assert!(
        wait_for(|| fake_tray::seen() == [MODIFY, DELETE, ADD]),
        "{:?}",
        fake_tray::seen()
    );
    assert_eq!(PANICS.load(Ordering::SeqCst), 0);
    assert!(system.has_icon());

    assert!(events.try_recv().is_err(), "the icon never went away");
    the_older_of_two_additions_does_not_count(&system, &events);
    system.shutdown().unwrap();
}

/// The taskbar starts anew during an addition, so a second one is made within the first:
/// only the answer to the second says whether the icon is there.
fn the_older_of_two_additions_does_not_count(
    system: &SystemThread,
    events: &Receiver<SystemEvent>,
) {
    // Refused, then taken: there is nothing to try again.
    nest(&[false, true]);
    assert!(system.has_icon(), "the newer addition was taken");
    thread::sleep(AFTER_A_RETRY);
    assert_eq!(fake_tray::seen(), [DELETE, ADD, DELETE, ADD]);
    assert!(events.try_recv().is_err(), "no change to tell");

    // Taken, then refused: the icon is not there, and it is tried again.
    nest(&[true, false]);
    assert!(!system.has_icon(), "the newer addition was refused");
    assert!(wait_for(|| system.has_icon()), "tried again");
    assert_eq!(fake_tray::seen(), [DELETE, ADD, DELETE, ADD, DELETE, ADD]);
    for now in [false, true] {
        let change = SystemEvent::IconShown(now);
        assert_eq!(events.recv_timeout(SOON).unwrap(), change);
    }
    assert_eq!(PANICS.load(Ordering::SeqCst), 0);
}

fn nest(answers: &[bool]) {
    fake_tray::forget();
    fake_tray::answer_additions(answers);
    fake_tray::restart_during(NIM_ADD);
    fake_tray::announce();
}
