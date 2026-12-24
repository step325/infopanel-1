//! The services started and the state the interface begins with.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::mpsc::channel;
use std::time::{Duration, SystemTime};

use ip_eval::Locale;
use ip_model::{Profiles, Settings};
use ip_overlay::Overlays;
use ip_render::SharedFrames;
use ip_sensors::{History, SensorStore};
use ip_store::Store;
use ip_ui::AppState;

use super::{Ended, Program};
use crate::AppError;
use crate::app::Wiring;
use crate::drawing::Painting;
use crate::fps::{Meters, Rate};
use crate::hook::Keyboard;
use crate::logging::Log;
use crate::mail::{Inbox, Mail};
use crate::publish::Publisher;
use crate::service::Service;
use crate::session::{Feed, Windows};
use crate::sources::Sources;
use crate::studio::Studio;

/// What the program is made of at its start.
pub(crate) struct Opening {
    pub(crate) store: Store,
    pub(crate) settings: Settings,
    /// Made up in the place of a damaged file.
    pub(crate) settings_made_up: bool,
    pub(crate) profiles: Profiles,
    pub(crate) log: Log,
    pub(crate) mail: Mail,
    pub(crate) inbox: Inbox,
    /// `None` where this system has no overlay windows.
    pub(crate) overlays: Option<Overlays>,
    pub(crate) ended: Ended,
}

/// The interval of the graphs, as the settings write it.
pub(super) fn graph_interval(settings: &Settings) -> Duration {
    let millis = u64::try_from(settings.target_graph_update_rate).unwrap_or(0);
    Duration::from_millis(millis)
}

/// The sensors and the drawing, running.
struct Engine {
    publisher: Publisher,
    feed: Feed,
    studio: Studio,
    drawing: Service,
    sources: Sources,
    sensors: Arc<SensorStore>,
    history: Arc<History>,
}

impl Engine {
    /// Starts the sources of the sensors and then the thread that draws.
    fn start(
        wiring: &Wiring,
        state: &AppState,
        locale: Locale,
        log: &Log,
        mail: &Mail,
    ) -> Result<Self, AppError> {
        let sensors = Arc::new(SensorStore::new());
        let history = Arc::new(History::new(graph_interval(&state.settings)));
        let folder = wiring.folders.program.clone();
        let settings = &state.settings;
        let sources = Sources::start(settings, &folder, wiring.demo_sensors, &sensors, log);
        let rate = Rate::default();
        rate.set(settings.target_frame_rate);
        let publisher = Publisher::new(state.store.dir().assets_root(), log.clone());
        let feed = Feed {
            frames: SharedFrames::new(),
            scenes: publisher.scenes.clone(),
            meters: Meters::default(),
            rate,
        };
        let studio = Studio::default();
        let painting = Painting {
            assets: state.store.dir().assets_root(),
            program: folder,
            scenes: feed.scenes.clone(),
            frames: feed.frames.clone(),
            sensors: sensors.clone(),
            history: history.clone(),
            locale,
            rate: feed.rate.clone(),
            meters: feed.meters.clone(),
            studio: studio.clone(),
            mail: mail.clone(),
            log: log.clone(),
        };
        let mut drawing = Service::new("drawing");
        drawing.start(move |cancel| painting.run(cancel))?;
        Ok(Self {
            publisher,
            feed,
            studio,
            drawing,
            sources,
            sensors,
            history,
        })
    }
}

/// The state the interface begins with, written the way the user reads dates and numbers.
fn first_state(store: Store, settings: Settings, profiles: Profiles, locale: &Locale) -> AppState {
    let mut state = AppState::new(store, settings, profiles);
    state.dates = locale.dates.clone();
    state.numbers = locale.numbers.clone();
    state.started = Some(SystemTime::now());
    state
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
            log,
            mail,
            inbox,
            overlays,
            ended,
        } = opening;
        let locale = crate::tools::locale(&log);
        let mut state = first_state(store, settings, profiles, &locale);
        let engine = Engine::start(wiring, &state, locale, &log, &mail)?;
        let feed = &engine.feed;
        let windows = overlays.map(|overlays| Windows::new(overlays, feed.clone(), log.clone()));
        let made_up = settings_made_up.then(|| state.settings.clone());
        let mut program = Self::assembled(wiring, engine, &state, (mail, inbox), log, ended);
        program.windows = windows;
        program.made_up = made_up;
        // Before the window: the overlays do not wait for it.
        program.sync(&state);
        state.overlays_shown = program.windows.as_ref().is_some_and(Windows::any);
        if wiring.owns_process {
            state.check_updates();
            program.autostart(&state.settings);
        }
        Ok((state, program))
    }

    /// The program around a running engine, with nothing shown and nothing pending.
    fn assembled(
        wiring: &Wiring,
        engine: Engine,
        state: &AppState,
        (mail, inbox): (Mail, Inbox),
        log: Log,
        ended: Ended,
    ) -> Self {
        Self {
            keyboard: Keyboard::new(state.hotkey_listening()),
            inbox: Some(inbox.events),
            mail,
            log,
            folder: wiring.folders.program.clone(),
            owns_process: wiring.owns_process,
            publisher: engine.publisher,
            feed: engine.feed,
            studio: engine.studio,
            drawing: engine.drawing,
            sources: Some(engine.sources),
            sensors: engine.sensors,
            history: engine.history,
            windows: None,
            waiting: HashSet::new(),
            canvas: None,
            settings_save: Default::default(),
            profiles_save: Default::default(),
            made_up: None,
            imported: Vec::new(),
            answers: channel(),
            sensors_read: None,
            thumbnails: HashMap::new(),
            fonts: None,
            autostart_asked: None,
            dialogs: Box::new(super::desktop::System),
            waker: None,
            ended,
            finished: false,
        }
    }
}
