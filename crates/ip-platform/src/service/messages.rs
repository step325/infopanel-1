//! What the program and the system thread tell each other.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::SyncSender;

use crate::{Hotkey, HotkeyAction, MenuCommand, ORIGINAL_ICON, PlatformError};

/// A hotkey that Windows did not register.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused {
    /// The hotkey.
    pub hotkey: Hotkey,
    /// The error number of Windows; usually the combination is taken.
    pub code: u32,
}

/// What happened in the system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SystemEvent {
    /// A choice from the icon.
    Menu(MenuCommand),
    /// A hotkey was pressed.
    Hotkey(HotkeyAction),
    /// The answer to [`SystemThread::set_hotkeys`], with those refused.
    HotkeysRegistered(Vec<Refused>),
    /// The icon appeared (`true`) or went away (`false`), as
    /// [`SystemThread::has_icon`] now says. Not told when the thread ends.
    IconShown(bool),
    /// The user clicked a notification.
    NotificationClicked,
    /// The computer is about to sleep: stop the panels before returning.
    Suspending,
    /// It woke up, a second ago: start the panels again.
    Resumed,
    /// The session is ending: stop the panels before returning.
    SessionEnding,
}

/// Told of what happens, on the system thread. It must not wait for that thread.
pub type SystemListener = Box<dyn FnMut(SystemEvent) + Send>;

/// How the system thread is started.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemOptions {
    /// Text shown over the icon.
    pub tooltip: String,
    /// The `.ico` file of the icon; `None` for no icon.
    pub icon: Option<&'static [u8]>,
}

impl Default for SystemOptions {
    fn default() -> Self {
        Self {
            tooltip: "infopanel-rs".to_owned(),
            icon: Some(ORIGINAL_ICON),
        }
    }
}

/// What is asked of the system thread.
#[derive(Debug)]
pub enum SystemCommand {
    /// Register these hotkeys in the place of those registered.
    Hotkeys(Vec<Hotkey>),
    /// Show a notification from the icon.
    Notify {
        /// Its title.
        title: String,
        /// Its text.
        text: String,
    },
    /// Remove the icon and the hotkeys and end.
    Quit,
}

/// Tells the system thread that commands are waiting for it.
pub type SystemWaker = Box<dyn Fn() + Send + Sync>;

/// How a system thread says whether it has started.
pub struct SystemReady {
    pub(super) answer: SyncSender<Result<SystemWaker, PlatformError>>,
    pub(super) icon: Arc<AtomicBool>,
}

impl SystemReady {
    /// Where the thread writes whether the icon is shown.
    pub fn icon_flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.icon)
    }

    /// The thread takes commands, and `waker` calls its attention to them. `false` when
    /// nobody waits any more, so the thread is to end.
    pub fn up(self, waker: SystemWaker) -> bool {
        self.answer.send(Ok(waker)).is_ok()
    }

    /// The thread cannot run.
    pub fn failed(self, why: PlatformError) {
        // Nobody left to tell if the send fails.
        drop(self.answer.send(Err(why)));
    }
}
