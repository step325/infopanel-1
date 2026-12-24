//! What the hook of the window messages keeps for the program: the presses of the
//! capture box of a hotkey and a request to close that came from outside. The rule is
//! that of `ip_ui::run`; the reading of the messages is in the Windows module.

#[cfg(test)]
mod tests;

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ip_platform::PressedKey;

/// The most presses kept; the oldest go first.
const HELD: usize = 32;

/// What to do with a message.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Verdict {
    /// Windows is not to see it.
    pub(crate) keep: bool,
    /// The interface has to be woken, as it will not see it either.
    pub(crate) wake: bool,
}

/// Shared by the hook and the program; clones share it.
#[derive(Clone, Default)]
pub(crate) struct Keyboard {
    presses: Arc<Mutex<VecDeque<PressedKey>>>,
    /// A capture box has the focus (`AppState::hotkey_listening`).
    listening: Arc<AtomicBool>,
    quit: Arc<AtomicBool>,
}

impl Keyboard {
    pub(crate) fn new(listening: Arc<AtomicBool>) -> Self {
        Self {
            listening,
            ..Self::default()
        }
    }

    fn presses(&self) -> MutexGuard<'_, VecDeque<PressedKey>> {
        self.presses.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A message: `press` if it is a new one, `system` if Windows would act on it.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub(crate) fn message(&self, press: Option<PressedKey>, system: bool) -> Verdict {
        let new = press.is_some();
        if let Some(press) = press {
            let mut presses = self.presses();
            presses.push_back(press);
            while presses.len() > HELD {
                presses.pop_front();
            }
        }
        let keep = system && self.listening.load(Ordering::Relaxed);
        Verdict {
            keep,
            wake: keep && new,
        }
    }

    /// The oldest press not taken.
    pub(crate) fn take(&self) -> Option<PressedKey> {
        self.presses().pop_front()
    }

    /// A window was asked to close from outside.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub(crate) fn ask_to_quit(&self) {
        self.quit.store(true, Ordering::SeqCst);
    }

    /// Whether that happened since the last call.
    pub(crate) fn quit_asked(&self) -> bool {
        self.quit.swap(false, Ordering::SeqCst)
    }
}
