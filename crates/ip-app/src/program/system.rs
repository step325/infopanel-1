//! What the program has of the system and of the network: what the system thread tells,
//! which is the notification icon and its menu (`MainWindow.xaml:166-262`), suspend,
//! resume and the end of the session (`App.xaml.cs:400-437`); the notification of a new
//! version (`UpdateChecker.cs:102-122`); and the web server.

use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::thread;
use std::time::{Duration, Instant};

use ip_model::InterfaceSettings;
use ip_platform::{MenuCommand, PlatformError, SystemEvent, SystemThread};
use ip_plugins::Fetch;
use ip_ui::{AppState, Page};

use super::hotkeys::Hotkeys;
use super::{Program, SOURCE};
use crate::logging::Log;
use crate::mail::Mail;
use crate::session::Feed;
use crate::shell::{Shell, listener};
use crate::web::Web;

/// For the shell to take the icon before the first round of a window that starts
/// hidden in the notification area.
const ICON_WAIT: Duration = Duration::from_secs(2);
const UPDATE_TITLE: &str = "InfoPanel Update Available";

/// What the program has of the system and of the network.
pub(super) struct System {
    pub(super) web: Web,
    /// How the releases of the program are read.
    pub(super) fetch: Arc<dyn Fetch>,
    /// `None` where there is no system thread.
    pub(super) thread: Option<SystemThread>,
    /// What that thread was given to register.
    pub(super) hotkeys: Hotkeys,
    /// The session of the system is ending: nothing waits long any more.
    pub(super) ending: bool,
    /// Told once the program has saved and stopped: the end of the session waits.
    done: Option<Sender<()>>,
    /// The first check of the releases, that of the start, has come back.
    checked: bool,
    /// A new version still to be notified, once there is an icon.
    notice: Option<String>,
}

impl System {
    /// Nothing started yet.
    pub(super) fn new(fetch: Arc<dyn Fetch>, feed: &Feed, mail: &Mail, log: &Log) -> Self {
        let (frames, rate) = (feed.frames.clone(), feed.rate.clone());
        Self {
            web: Web::new(frames, rate, mail.clone(), log.clone()),
            fetch,
            thread: None,
            hotkeys: Hotkeys::default(),
            ending: false,
            done: None,
            checked: false,
            notice: None,
        }
    }

    /// The first check that comes back is notified if it found a newer version, as
    /// only that of the start is in the original.
    pub(super) fn releases_checked(&mut self, newer: Option<&str>) {
        if !std::mem::replace(&mut self.checked, true) {
            self.notice = newer.map(|version| format!("Version {version} is ready to download."));
            self.notify();
        }
    }

    /// Without an icon nothing is shown: the notification waits for it.
    fn notify(&mut self) {
        let Some(thread) = self.thread.as_ref().filter(|thread| thread.has_icon()) else {
            return;
        };
        // A thread that is gone has no icon to notify from.
        if let Some(text) = self.notice.take() {
            drop(thread.notify(UPDATE_TITLE, &text));
        }
    }

    /// Answers the end of the session and removes the icon; why the thread did not end
    /// well, if it did not.
    pub(super) fn stop(&mut self) -> Option<PlatformError> {
        // Before waiting for the thread, which may be waiting for this.
        answer(self.done.take());
        self.thread.take()?.shutdown().err()
    }
}

/// Whether the window is to be hidden from its first round.
fn starts_hidden(settings: &InterfaceSettings) -> bool {
    settings.start_minimized && settings.minimize_to_tray
}

/// Lets the system thread go on, where it was waiting.
fn answer(done: Option<Sender<()>>) {
    if let Some(done) = done {
        // Given up if Windows did not wait any longer.
        let _ = done.send(());
    }
}

fn open_page(state: &mut AppState, page: Page) {
    state.go_to(page);
    state.show_window();
}

/// A choice from the icon (`MainWindow.xaml.cs:202-262`).
fn chosen(state: &mut AppState, command: MenuCommand) {
    match command {
        MenuCommand::Open => state.show_window(),
        MenuCommand::Profiles => open_page(state, Page::Profiles),
        MenuCommand::Design => open_page(state, Page::Design),
        MenuCommand::Updates => open_page(state, Page::Updates),
        MenuCommand::Plugins => open_page(state, Page::Plugins),
        MenuCommand::UsbPanels => open_page(state, Page::UsbPanels),
        MenuCommand::Settings => open_page(state, Page::Settings),
        MenuCommand::Logs => open_page(state, Page::Logs),
        MenuCommand::About => open_page(state, Page::About),
        MenuCommand::Exit => state.exit(),
    }
}

impl Program {
    /// Starts the system thread and says whether the window has an icon to hide in.
    /// The icon comes on its own time: a window that starts hidden waits a little for
    /// it, and one that comes later is told as an event.
    pub(super) fn start_system(&mut self, shell: &dyn Shell, state: &mut AppState) {
        let thread = match shell.start(listener(self.mail.clone())) {
            Ok(thread) => thread,
            Err(error) => {
                let said = format!("no notification icon: {error}");
                return self.log.info(SOURCE, &said);
            }
        };
        if starts_hidden(&state.settings.ui) {
            let until = Instant::now() + ICON_WAIT;
            while !thread.has_icon() && Instant::now() < until {
                thread::sleep(Duration::from_millis(20));
            }
        }
        state.tray_available = thread.has_icon();
        self.system.thread = Some(thread);
    }

    /// What the system thread heard; `done` is waited for by Windows.
    pub(super) fn heard_system(
        &mut self,
        state: &mut AppState,
        event: SystemEvent,
        done: Option<Sender<()>>,
    ) {
        match event {
            SystemEvent::Menu(command) => chosen(state, command),
            SystemEvent::IconShown(shown) => {
                state.tray_available = shown;
                self.system.notify();
            }
            SystemEvent::NotificationClicked => open_page(state, Page::Updates),
            // The plugins are left alone, as the original leaves them.
            SystemEvent::Suspending => {
                self.log.info(SOURCE, "the system suspends");
                self.suspend_panels();
                answer(done);
            }
            SystemEvent::Resumed => {
                self.log.info(SOURCE, "the system resumed");
                self.resume_panels();
            }
            SystemEvent::SessionEnding => {
                self.log.info(SOURCE, "the session is ending");
                self.system.ending = true;
                self.system.done = done;
                state.leave_now();
            }
            SystemEvent::Hotkey(action) => self.hotkey_pressed(state, action),
            SystemEvent::HotkeysRegistered(refused) => self.hotkeys_answered(state, &refused),
        }
    }
}
