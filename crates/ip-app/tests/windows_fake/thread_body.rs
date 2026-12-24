//! The window thread itself: it does what it is asked and says so.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};

use ip_model::{Guid, Profile};
use ip_overlay::{Command, Ready};

use super::Opened;

/// Where the window thread tells what it was asked.
pub(super) struct Asked {
    pub(super) open: Sender<Opened>,
    pub(super) close: Sender<Guid>,
    pub(super) update: Sender<Profile>,
}

pub(super) fn body(commands: Receiver<Command>, ready: Ready, told: Asked, deaf: Arc<AtomicBool>) {
    let mut held = Vec::new();
    let (wake, woken) = channel::<()>();
    ready.up(Box::new(move || {
        let _ = wake.send(());
    }));
    while woken.recv().is_ok() {
        for command in commands.try_iter() {
            match command {
                Command::Open(profile, source) => drop(told.open.send((profile.guid, source))),
                Command::Close(profile) => drop(told.close.send(profile)),
                Command::Update(profile) => drop(told.update.send(*profile)),
                Command::Ping(reply) if !deaf.load(Ordering::SeqCst) => drop(reply.send(())),
                // Held: a thread that is stuck neither answers nor refuses.
                Command::Ping(reply) => held.push(reply),
                Command::Quit => return,
            }
        }
    }
}
