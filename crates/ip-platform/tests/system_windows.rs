//! The real system thread: the messages of Windows are sent to its window. Under Wine
//! this proves that the plumbing holds, not that real Windows sends these messages, nor
//! that the icon and the menu are seen.

#![cfg(windows)]
#![allow(unsafe_code, clippy::unwrap_used, clippy::panic)]

use std::ptr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::{Duration, Instant};

use ip_platform::{
    Hotkey, HotkeyAction, MenuCommand, StopwatchAction, SystemEvent, SystemOptions, SystemThread,
};
use windows_sys::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowW, SendMessageW, WM_APP, WM_CLOSE, WM_ENDSESSION, WM_HOTKEY, WM_LBUTTONUP,
    WM_POWERBROADCAST, WM_QUERYENDSESSION,
};

const SOON: Duration = Duration::from_secs(10);
/// Ctrl+Alt+Shift+F11, without repetition.
const MODIFIERS: u32 = 0x4007;
const CODE: u32 = 0x7a;

fn window() -> HWND {
    let name: Vec<u16> = "infopanel-rs.system\0".encode_utf16().collect();
    // SAFETY: NUL terminated name.
    unsafe { FindWindowW(name.as_ptr(), ptr::null()) }
}

/// Sends and waits for the answer of the window.
fn send(message: u32, wparam: WPARAM, lparam: LPARAM) -> isize {
    // SAFETY: a message without pointers.
    unsafe { SendMessageW(window(), message, wparam, lparam) }
}

/// Whether this thread can take the combination; it gives it back.
fn free() -> bool {
    // SAFETY: a hotkey of this thread, with no window.
    unsafe {
        let taken = RegisterHotKey(ptr::null_mut(), 9, MODIFIERS, CODE) != 0;
        if taken {
            UnregisterHotKey(ptr::null_mut(), 9);
        }
        taken
    }
}

/// A thread whose listener takes its time, and counts those it has finished with.
fn start() -> (SystemThread, Receiver<SystemEvent>, Arc<AtomicUsize>) {
    let (sender, events) = channel();
    let finished = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&finished);
    let listener = Box::new(move |event| {
        // Whether this Wine takes the icon, and when, is not what is tried here.
        if matches!(event, SystemEvent::IconShown(_)) {
            return;
        }
        thread::sleep(Duration::from_millis(100));
        count.fetch_add(1, Ordering::SeqCst);
        sender.send(event).unwrap();
    });
    let system = SystemThread::start(SystemOptions::default(), listener).unwrap();
    (system, events, finished)
}

/// Registers a combination twice, presses it and removes it.
fn hotkeys_are_registered_told_and_given_back(
    system: &SystemThread,
    events: &Receiver<SystemEvent>,
) {
    let action = HotkeyAction::Stopwatch(StopwatchAction::Start);
    let hotkey = Hotkey {
        modifiers: MODIFIERS,
        virtual_key: CODE,
        action: action.clone(),
    };
    system
        .set_hotkeys(vec![hotkey.clone(), hotkey.clone()])
        .unwrap();
    let SystemEvent::HotkeysRegistered(refused) = events.recv_timeout(SOON).unwrap() else {
        panic!("no answer");
    };
    assert_eq!(refused.len(), 1, "the same combination twice: {refused:?}");
    assert_eq!(refused[0].hotkey, hotkey);
    assert!(!free(), "registered");
    send(WM_HOTKEY, 1, 0);
    assert_eq!(events.try_recv().unwrap(), SystemEvent::Hotkey(action));

    system.set_hotkeys(Vec::new()).unwrap();
    let none = SystemEvent::HotkeysRegistered(Vec::new());
    assert_eq!(events.recv_timeout(SOON).unwrap(), none);
    assert!(free(), "unregistered");
}

/// One test: there is one window of that name to find.
#[test]
fn the_messages_of_windows_reach_the_listener() {
    let (system, events, finished) = start();
    assert!(!window().is_null());

    // The answer to Windows comes after the listener has returned.
    assert_eq!(send(WM_POWERBROADCAST, 4, 0), 1);
    assert_eq!(finished.load(Ordering::SeqCst), 1);
    assert_eq!(events.try_recv().unwrap(), SystemEvent::Suspending);

    let at = Instant::now();
    send(WM_POWERBROADCAST, 18, 0);
    send(WM_POWERBROADCAST, 7, 0);
    assert_eq!(events.recv_timeout(SOON).unwrap(), SystemEvent::Resumed);
    assert!(
        at.elapsed() >= Duration::from_millis(900),
        "{:?}",
        at.elapsed()
    );

    assert_eq!(send(WM_QUERYENDSESSION, 0, 0), 1);
    send(WM_ENDSESSION, 0, 0);
    assert!(events.try_recv().is_err(), "only asked, or given up");
    send(WM_ENDSESSION, 1, 0);
    assert_eq!(events.try_recv().unwrap(), SystemEvent::SessionEnding);

    send(WM_APP + 1, 1, WM_LBUTTONUP as LPARAM);
    let open = SystemEvent::Menu(MenuCommand::Open);
    assert_eq!(events.try_recv().unwrap(), open);
    send(WM_CLOSE, 0, 0);
    assert!(!window().is_null(), "closing the hidden window is ignored");
    system.notify("title", "text").unwrap();

    hotkeys_are_registered_told_and_given_back(&system, &events);

    system.shutdown().unwrap();
    assert!(window().is_null());
}
