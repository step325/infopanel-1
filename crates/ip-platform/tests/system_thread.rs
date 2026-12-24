//! The handle of the system thread, with a made up thread in the place of that of
//! Windows: what is asked of it arrives, and it can always be ended.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use ip_platform::{
    Hotkey, HotkeyAction, PlatformError, StopwatchAction, SystemCommand, SystemEvent,
    SystemListener, SystemThread,
};

const SOON: Duration = Duration::from_secs(10);

/// A thread that reports each command it takes and tells the listener of each
/// notification asked, as if it had been clicked.
fn fake(mut listener: SystemListener) -> (SystemThread, Receiver<String>) {
    let (seen, commands_seen) = channel();
    let thread = SystemThread::spawn(move |commands, ready| {
        let (wake, woken) = channel::<()>();
        let flag = ready.icon_flag();
        assert!(ready.up(Box::new(move || {
            let _ = wake.send(());
        })));
        while woken.recv().is_ok() {
            while let Ok(command) = commands.try_recv() {
                let text = match command {
                    SystemCommand::Hotkeys(hotkeys) => format!("hotkeys {}", hotkeys.len()),
                    SystemCommand::Notify { title, text } => {
                        flag.store(true, Ordering::SeqCst);
                        listener(SystemEvent::NotificationClicked);
                        format!("notify {title} {text}")
                    }
                    SystemCommand::Quit => return drop(seen.send("quit".to_owned())),
                };
                seen.send(text).unwrap();
            }
        }
    })
    .unwrap();
    (thread, commands_seen)
}

#[test]
fn what_is_asked_arrives_and_dropping_ends_the_thread() {
    let (system, seen) = fake(Box::new(|_| {}));
    assert!(!system.has_icon());
    let hotkey = Hotkey {
        modifiers: 2,
        virtual_key: 0x70,
        action: HotkeyAction::Stopwatch(StopwatchAction::Stop),
    };
    system.set_hotkeys(vec![hotkey]).unwrap();
    assert_eq!(seen.recv_timeout(SOON).unwrap(), "hotkeys 1");
    system.notify("Update", "1.2.3").unwrap();
    assert_eq!(seen.recv_timeout(SOON).unwrap(), "notify Update 1.2.3");
    assert!(system.has_icon());
    drop(system);
    assert_eq!(seen.recv_timeout(SOON).unwrap(), "quit");
}

/// The listener runs on the system thread: ending from there must not wait for it.
#[test]
fn the_listener_may_end_the_thread() {
    let held: Arc<Mutex<Option<SystemThread>>> = Arc::default();
    let own = Arc::clone(&held);
    let (done, ended) = channel();
    let (system, seen) = fake(Box::new(move |_| {
        let system = own.lock().unwrap().take().unwrap();
        done.send(system.shutdown().is_ok()).unwrap();
    }));
    let mut slot = held.lock().unwrap();
    system.notify("a", "b").unwrap();
    *slot = Some(system);
    drop(slot);
    assert!(ended.recv_timeout(SOON).unwrap());
    assert_eq!(seen.recv_timeout(SOON).unwrap(), "notify a b");
    assert_eq!(seen.recv_timeout(SOON).unwrap(), "quit");
}

#[test]
fn a_thread_that_cannot_run_says_why() {
    let failed = SystemThread::spawn(|_, ready| {
        ready.failed(PlatformError::Unsupported("a system thread"));
    });
    assert!(matches!(failed, Err(PlatformError::Unsupported(_))));
    let silent = SystemThread::spawn(|_, _| thread::yield_now());
    assert!(matches!(silent, Err(PlatformError::Thread(_))));
}

#[cfg(not(windows))]
#[test]
fn only_windows_has_a_system_thread() {
    let found = SystemThread::start(ip_platform::SystemOptions::default(), Box::new(|_| {}));
    assert!(matches!(found, Err(PlatformError::Unsupported(_))));
    let options = ip_platform::SystemOptions::default();
    assert_eq!(options.tooltip, "infopanel-rs");
}
