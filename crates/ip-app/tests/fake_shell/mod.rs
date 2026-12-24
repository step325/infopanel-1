//! A system thread made up by the test: it tells what the test says, on a thread of its
//! own as the real one, waits there for the listener, and notes what the program asks.

#![allow(dead_code, clippy::unwrap_used)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use ip_app::Shell;
use ip_app::app::Wiring;
use ip_model::InterfaceSettings;
use ip_platform::{
    Hotkey, PlatformError, SystemCommand, SystemEvent, SystemListener, SystemThread,
};
use ip_store::{DataDir, Store, fresh_settings};

use crate::common::{Scratch, wiring};
use crate::windows_fake::{LIMIT, Window, frame};

enum Poke {
    Commands,
    Tell(SystemEvent, Sender<()>),
    Icon(bool, Sender<()>),
}

#[derive(Clone, Default)]
pub struct FakeShell {
    /// The shell takes the icon this long after the start; never if `None`.
    pub icon_after: Option<Duration>,
    /// The title and text of each notification asked.
    pub notified: Arc<Mutex<Vec<(String, String)>>>,
    /// The hotkeys of each registration asked, in order.
    pub hotkeys: Arc<Mutex<Vec<Vec<Hotkey>>>>,
    /// The program in front, as the test says.
    pub front: Arc<Mutex<Option<String>>>,
    /// The program asked the thread to remove the icon and end.
    pub ended: Arc<AtomicBool>,
    script: Arc<Mutex<Option<Sender<Poke>>>>,
}

impl std::fmt::Debug for FakeShell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("FakeShell")
    }
}

impl FakeShell {
    /// One whose icon is there at once.
    pub fn with_icon() -> Self {
        Self::icon_in(Duration::ZERO)
    }

    /// One whose shell takes the icon after `wait`.
    pub fn icon_in(wait: Duration) -> Self {
        Self {
            icon_after: Some(wait),
            ..Self::default()
        }
    }

    fn run(
        self,
        mut listener: SystemListener,
        commands: &Receiver<SystemCommand>,
        flag: &AtomicBool,
        poked: Receiver<Poke>,
    ) {
        if let Some(after) = self.icon_after {
            thread::sleep(after);
            flag.store(true, Ordering::SeqCst);
            listener(SystemEvent::IconShown(true));
        }
        for poke in poked {
            match poke {
                Poke::Commands => {
                    for command in commands.try_iter() {
                        match command {
                            SystemCommand::Notify { title, text } => {
                                self.notified.lock().unwrap().push((title, text));
                            }
                            SystemCommand::Quit => {
                                return self.ended.store(true, Ordering::SeqCst);
                            }
                            SystemCommand::Hotkeys(wanted) => {
                                self.hotkeys.lock().unwrap().push(wanted);
                            }
                        }
                    }
                }
                Poke::Tell(event, returned) => {
                    listener(event);
                    let _ = returned.send(());
                }
                Poke::Icon(shown, returned) => {
                    flag.store(shown, Ordering::SeqCst);
                    listener(SystemEvent::IconShown(shown));
                    let _ = returned.send(());
                }
            }
        }
    }

    fn poke(&self, poke: Poke) {
        let script = self.script.lock().unwrap();
        let sent = script.as_ref().map(|script| script.send(poke).is_ok());
        assert_eq!(sent, Some(true), "no system thread");
    }

    /// Tells `event` on the system thread and steps the window until the listener has
    /// returned, as Windows waits for it.
    pub fn tell(&self, window: &mut Window, event: SystemEvent) {
        let (returned, at) = channel();
        self.poke(Poke::Tell(event, returned));
        step_until(window, &at);
    }

    /// Tells `event` while the interface does not run, as when a window of the system to
    /// choose a file holds it; returns once the listener has.
    pub fn tell_unheeded(&self, event: SystemEvent) {
        let (returned, at) = channel();
        self.poke(Poke::Tell(event, returned));
        at.recv_timeout(LIMIT).unwrap();
    }

    /// The shell takes the icon, or loses it.
    pub fn icon(&self, window: &mut Window, shown: bool) {
        let (returned, at) = channel();
        self.poke(Poke::Icon(shown, returned));
        step_until(window, &at);
    }
}

fn step_until(window: &mut Window, returned: &Receiver<()>) {
    let started = Instant::now();
    while returned.try_recv().is_err() {
        assert!(started.elapsed() < LIMIT, "the listener did not return");
        frame(window);
    }
}

impl Shell for FakeShell {
    fn foreground_process(&self) -> Option<String> {
        self.front.lock().unwrap().clone()
    }

    fn start(&self, listener: SystemListener) -> Result<SystemThread, PlatformError> {
        let (poke, poked) = channel();
        *self.script.lock().unwrap() = Some(poke.clone());
        let fake = self.clone();
        SystemThread::spawn(move |commands, ready| {
            let flag = ready.icon_flag();
            let waker = Box::new(move || drop(poke.send(Poke::Commands)));
            if ready.up(waker) {
                fake.run(listener, &commands, &flag, poked);
            }
        })
    }
}

/// The demo data with the interface settings changed, and `shell` for the system.
pub fn program(
    scratch: &Scratch,
    shell: &FakeShell,
    change: impl FnOnce(&mut InterfaceSettings),
) -> Wiring {
    let mut wiring = wiring(scratch);
    wiring.shell = Arc::new(shell.clone());
    let store = Store::new(DataDir::new(scratch.path().join("data")));
    let mut settings = fresh_settings();
    change(&mut settings.ui);
    store.save_settings(&settings).unwrap();
    wiring
}
