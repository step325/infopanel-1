//! The program behind the main window: the `Backend` of `ip-ui`. It lives on the
//! interface thread, which is the main one, and between two frames hears the other
//! threads, hands the profiles to the drawing and to the overlay windows, and saves.
//!
//! The other threads are that of the drawing, that of the overlay windows, those of the
//! sensors and, for one call each, those of the network and of the system.

mod autostart;
mod backend;
mod closing;
mod desktop;
mod editing;
mod engine;
mod front;
mod hotkeys;
mod online;
mod open;
mod panels;
mod places;
mod plugins;
mod round;
mod saves;
mod sensors;
mod sync;
mod system;
mod web;

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use ip_frame::Frame;
use ip_model::{Guid, Settings};
use ip_render::{FontLibrary, Subscription};
use ip_sensors::{History, SensorStore};
use ip_ui::{Thumbnail, Waker};

use crate::AppError;
use crate::hook::Keyboard;
use crate::latest::Latest;
use crate::logging::Log;
use crate::mail::Mail;
use crate::panels::{Hardware, Panels};
use crate::plugins::Plugins;
use crate::publish::Publisher;
use crate::saving::Debounce;
use crate::service::Service;
use crate::session::{Event, Feed, Grip, Windows};
use crate::shell::Shell;
use crate::sources::Sources;
use crate::studio::Studio;
use editing::Editing;
pub(crate) use open::Opening;
use system::System;

const SOURCE: &str = "program";

/// Where the program leaves why it could not end well.
pub(crate) type Ended = Arc<Mutex<Option<AppError>>>;

/// The subscription of the canvas and the number of the frame last taken from it.
struct Canvas {
    profile: Guid,
    subscription: Subscription,
    taken: u64,
}

/// The program, as the interface sees it.
pub struct Program {
    mail: Mail,
    /// `None` once the program is ending: nobody is answered any more.
    inbox: Option<Receiver<Event>>,
    log: Log,
    publisher: Publisher,
    feed: Feed,
    studio: Studio,
    drawing: Service,
    /// The USB panels.
    panels: Panels,
    /// The plugins and their hosts.
    plugins: Plugins,
    /// When the plugins were last put in the page.
    plugins_told: Option<Instant>,
    /// Where the devices and the driver are read.
    hardware: Arc<dyn Hardware>,
    /// The driver of the sensors was missing or old when last looked at.
    driver_lacking: bool,
    /// When their state was last put in the page.
    panels_told: Option<Instant>,
    sources: Option<Sources>,
    sensors: Arc<SensorStore>,
    history: Arc<History>,
    windows: Option<Windows>,
    /// The mouse and the keyboard of the overlay windows.
    editing: Editing,
    /// What the window thread knows of the selection.
    grip: Grip,
    /// The profiles told to wait for their program.
    waiting: HashSet<Guid>,
    canvas: Option<Canvas>,
    settings_save: Debounce,
    /// Where the windows were put, to be written.
    places: places::Places,
    /// The settings put in the place of a damaged file, which they are not to be
    /// written over until the user changes something.
    made_up: Option<Settings>,
    /// Imported profiles whose HWiNFO sensors are still to be bound.
    imported: Vec<Guid>,
    answers: (Sender<online::Answer>, Receiver<online::Answer>),
    sensors_read: Option<Instant>,
    /// The pictures of the panels as last drawn.
    thumbnails: HashMap<Thumbnail, Frame>,
    fonts: Option<FontLibrary>,
    /// What the task of the start with Windows was last asked to be.
    autostart_asked: Option<(bool, i32)>,
    /// Who registers or removes that task; `None` leaves it as it is.
    startup: Option<Latest<(bool, i32)>>,
    /// The program in front is asked here.
    shell: Arc<dyn Shell>,
    front: front::Front,
    keyboard: Keyboard,
    /// The notification icon, the events of the system, the web server.
    system: System,
    dialogs: Box<dyn desktop::Dialogs>,
    /// Set when the window exists.
    waker: Option<Waker>,
    ended: Ended,
    finished: bool,
}

impl Program {
    /// Whether the program has ended: the window can go.
    pub fn finished(&self) -> bool {
        self.finished
    }

    #[cfg(windows)]
    pub(crate) fn keyboard(&self) -> Keyboard {
        self.keyboard.clone()
    }

    #[cfg(windows)]
    pub(crate) fn mail(&self) -> Mail {
        self.mail.clone()
    }
}

impl Drop for Program {
    /// A program whose window could not be opened, or did not say it was closing.
    fn drop(&mut self) {
        self.stop();
    }
}
