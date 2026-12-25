//! The services started and the state the interface begins with.

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Instant, SystemTime};

use ip_eval::Locale;
use ip_model::{Profiles, Settings};
use ip_overlay::Overlays;
use ip_store::Store;
use ip_ui::{AppState, Warning};

use super::autostart::startup_task;
use super::editing::Editing;
use super::engine::Engine;
use super::online::{Answer, Reply};
use super::sensors::{driver_to_ask_about, lacking};
use super::{Ended, Program, System};
use crate::AppError;
use crate::app::Wiring;
use crate::hook::Keyboard;
use crate::logging::Log;
use crate::mail::{Inbox, Mail};
use crate::panels::Panels;
use crate::session::{Grip, Windows};

/// What the program is made of at its start.
pub(crate) struct Opening {
    pub(crate) store: Store,
    pub(crate) settings: Settings,
    /// Made up in the place of a damaged file.
    pub(crate) settings_made_up: bool,
    pub(crate) profiles: Profiles,
    /// What the user is to be told of the files read.
    pub(crate) warnings: Vec<Warning>,
    pub(crate) log: Log,
    pub(crate) mail: Mail,
    pub(crate) inbox: Inbox,
    /// `None` where this system has no overlay windows.
    pub(crate) overlays: Option<Overlays>,
    /// Shared with whoever hears the windows.
    pub(crate) grip: Grip,
    pub(crate) ended: Ended,
    /// When the program started, before it wrote anything in its log.
    pub(crate) started: SystemTime,
}

/// The state the interface begins with, written the way the user reads dates and numbers.
fn first_state(store: Store, settings: Settings, profiles: Profiles, locale: &Locale) -> AppState {
    let mut state = AppState::new(store, settings, profiles);
    state.dates = locale.dates.clone();
    state.numbers = locale.numbers.clone();
    state
}

type Answers = (Sender<Answer>, Receiver<Answer>);

/// What ties a program to what is around it: its mail both ways, its log and where the
/// error it ends with is left.
type Ties = (Mail, Inbox, Log, Ended);

/// Where the answers of the threads of one call come back, and the way there.
fn answering(mail: &Mail) -> (Answers, Reply) {
    let answers = channel();
    let reply = Reply {
        answers: answers.0.clone(),
        mail: mail.clone(),
    };
    (answers, reply)
}

impl Program {
    /// Starts the sensors, the drawing and the overlay windows, and gives the state of
    /// the interface with the program behind it.
    pub(crate) fn open(wiring: &Wiring, opening: Opening) -> Result<(AppState, Self), AppError> {
        let Opening {
            store,
            settings,
            settings_made_up,
            profiles,
            warnings,
            log,
            mail,
            inbox,
            overlays,
            grip,
            ended,
            started,
        } = opening;
        let locale = crate::tools::locale(&log);
        let mut state = first_state(store, settings, profiles, &locale);
        state.started = Some(started);
        warnings.into_iter().for_each(|warning| state.warn(warning));
        let engine = Engine::start(wiring, &state, locale, &log, &mail)?;
        let feed = &engine.feed;
        let windows = overlays.map(|overlays| Windows::new(overlays, feed.clone(), log.clone()));
        let made_up = settings_made_up.then(|| state.settings.clone());
        let mut program = Self::assembled(wiring, engine, &state, (mail, inbox, log, ended));
        program.windows = windows;
        program.grip = grip;
        program.made_up = made_up;
        program.run_panels(&mut state, Instant::now());
        program.run_web(&mut state);
        state.plugins.folder = wiring.folders.plugins.clone();
        // Before the window: one that starts hidden needs the icon at its first round.
        program.start_system(wiring.shell.as_ref(), &mut state);
        // Before the window: the overlays do not wait for it.
        program.sync(&state);
        program.warn_of_the_reads(&mut state);
        state.overlays_shown = program.windows.as_ref().is_some_and(Windows::any);
        if wiring.owns_process {
            state.check_updates();
        }
        program.autostart(&state.settings);
        let driver = program.hardware.pawnio();
        state.driver_missing = driver.and_then(|d| driver_to_ask_about(&state.settings, d));
        program.driver_lacking = driver.is_some_and(lacking);
        Ok((state, program))
    }

    /// The program around a running engine, with nothing shown and nothing pending.
    fn assembled(wiring: &Wiring, engine: Engine, state: &AppState, ties: Ties) -> Self {
        let (mail, inbox, log, ended) = ties;
        let (answers, reply) = answering(&mail);
        let dialogs = super::desktop::system(wiring, &log);
        let (hardware, frames) = (wiring.hardware.clone(), engine.feed.frames.clone());
        Self {
            panels: Panels::new(hardware.clone(), frames, log.clone(), mail.clone()),
            plugins: engine.plugins,
            plugins_told: None,
            hardware,
            driver_lacking: false,
            panels_told: None,
            startup: wiring.startup.clone().map(|task| startup_task(task, reply)),
            shell: wiring.shell.clone(),
            front: Default::default(),
            keyboard: Keyboard::new(state.hotkey_listening()),
            system: System::new(wiring.plugins.fetch(), &engine.feed, &mail, &log),
            inbox: Some(inbox.events),
            mail,
            log,
            publisher: engine.publisher,
            feed: engine.feed,
            studio: engine.studio,
            drawing: engine.drawing,
            sources: Some(engine.sources),
            sensors: engine.sensors,
            history: engine.history,
            windows: None,
            editing: Editing::default(),
            grip: Grip::default(),
            waiting: HashSet::new(),
            canvas: None,
            settings_save: Default::default(),
            places: Default::default(),
            made_up: None,
            imported: Vec::new(),
            answers,
            sensors_read: None,
            thumbnails: HashMap::new(),
            fonts: None,
            autostart_asked: None,
            dialogs,
            waker: None,
            ended,
            finished: false,
        }
    }
}
