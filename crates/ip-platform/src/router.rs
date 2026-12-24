//! What the hidden window of the system thread makes of what Windows tells it. Plain
//! code, tried on Linux; the window only translates its messages and carries out the
//! effects.

use std::time::Duration;

use crate::{HotkeyAction, MenuCommand, SystemEvent};

/// The wait between the resume and the restart of the panels (`App.xaml.cs:419-424`).
pub const RESUME_DELAY: Duration = Duration::from_millis(1000);

// Mouse messages of the icon and `PBT_` codes of the power messages.
const LEFT_BUTTON_UP: u32 = 0x202;
const RIGHT_BUTTON_UP: u32 = 0x205;
const BALLOON_CLICK: u32 = 0x405;
const SUSPEND: usize = 4;
const RESUME_CRITICAL: usize = 6;
const RESUME_SUSPEND: usize = 7;
const RESUME_AUTOMATIC: usize = 18;

/// What the window was told.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    /// A mouse message of the icon.
    Tray(u32),
    /// The number chosen from the menu.
    Chosen(u32),
    /// The number of the hotkey pressed.
    Hotkey(i32),
    /// The code of a power message.
    Power(usize),
    /// The session ends (`true`), or another program stopped its end.
    SessionEnd(bool),
    /// The wait after a resume is over.
    ResumeDue,
    /// Explorer started anew and has no icon of ours.
    TaskbarCreated,
}

/// What the window has to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    /// Tell the program, and wait for it to return.
    Tell(SystemEvent),
    /// Show the menu of the icon.
    ShowMenu,
    /// Add the icon.
    AddIcon,
    /// Send [`Signal::ResumeDue`] after [`RESUME_DELAY`].
    ResumeLater,
    /// Forget a resume still to be told.
    CancelResume,
}

/// What the system thread remembers between messages.
#[derive(Debug, Default)]
pub struct Router {
    registered: Vec<(i32, HotkeyAction)>,
    asleep: bool,
}

impl Router {
    /// The hotkey of this number has been registered.
    pub fn register(&mut self, id: i32, action: HotkeyAction) {
        self.registered.push((id, action));
    }

    /// Forgets the hotkeys and gives their numbers, to unregister them.
    pub fn take_registered(&mut self) -> Vec<i32> {
        self.registered.drain(..).map(|(id, _)| id).collect()
    }

    /// What to do for what was told.
    pub fn route(&mut self, signal: Signal) -> Vec<Effect> {
        let told = |event| vec![Effect::Tell(event)];
        match signal {
            Signal::Tray(LEFT_BUTTON_UP) => told(SystemEvent::Menu(MenuCommand::Open)),
            Signal::Tray(RIGHT_BUTTON_UP) => vec![Effect::ShowMenu],
            Signal::Tray(BALLOON_CLICK) => told(SystemEvent::NotificationClicked),
            Signal::Tray(_) => Vec::new(),
            Signal::Chosen(id) => MenuCommand::from_id(id)
                .map(SystemEvent::Menu)
                .map_or_else(Vec::new, told),
            Signal::Hotkey(id) => self.pressed(id).map_or_else(Vec::new, told),
            Signal::Power(code) => self.power(code),
            Signal::SessionEnd(false) => Vec::new(),
            Signal::SessionEnd(true) => {
                let ending = Effect::Tell(SystemEvent::SessionEnding);
                vec![Effect::CancelResume, ending]
            }
            Signal::ResumeDue => told(SystemEvent::Resumed),
            Signal::TaskbarCreated => vec![Effect::AddIcon],
        }
    }

    fn pressed(&self, id: i32) -> Option<SystemEvent> {
        let found = self.registered.iter().find(|(own, _)| *own == id);
        found.map(|(_, action)| SystemEvent::Hotkey(action.clone()))
    }

    fn power(&mut self, code: usize) -> Vec<Effect> {
        match code {
            SUSPEND => {
                self.asleep = true;
                let suspending = Effect::Tell(SystemEvent::Suspending);
                vec![Effect::CancelResume, suspending]
            }
            // The second message of a resume is that with the user there: it counts
            // only if it is the first to come.
            RESUME_SUSPEND if !self.asleep => Vec::new(),
            RESUME_SUSPEND | RESUME_AUTOMATIC | RESUME_CRITICAL => {
                self.asleep = false;
                vec![Effect::ResumeLater]
            }
            _ => Vec::new(),
        }
    }
}
