//! The sources of the sensors and the thread that draws, started together.

use std::sync::Arc;
use std::time::Duration;

use ip_eval::Locale;
use ip_model::Settings;
use ip_render::SharedFrames;
use ip_sensors::{History, SensorStore};
use ip_ui::AppState;

use crate::AppError;
use crate::app::Wiring;
use crate::drawing::Painting;
use crate::fps::{Meters, Rate};
use crate::logging::Log;
use crate::mail::Mail;
use crate::plugins::{Plugins, Start};
use crate::publish::Publisher;
use crate::service::Service;
use crate::session::Feed;
use crate::sources::Sources;
use crate::studio::Studio;

/// The interval of the graphs, as the settings write it.
pub(super) fn graph_interval(settings: &Settings) -> Duration {
    let millis = u64::try_from(settings.target_graph_update_rate).unwrap_or(0);
    Duration::from_millis(millis)
}

/// The sensors and the drawing, running.
pub(super) struct Engine {
    pub(super) publisher: Publisher,
    pub(super) feed: Feed,
    pub(super) studio: Studio,
    pub(super) drawing: Service,
    pub(super) sources: Sources,
    pub(super) plugins: Plugins,
    pub(super) sensors: Arc<SensorStore>,
    pub(super) history: Arc<History>,
}

/// The plugins that are on, started away from the interface.
fn plugins(
    wiring: &Wiring,
    state: &AppState,
    sensors: &Arc<SensorStore>,
    log: &Log,
    mail: &Mail,
) -> Plugins {
    Plugins::start(Start {
        folders: &wiring.folders,
        store: state.store.clone(),
        sensors: sensors.clone(),
        system: wiring.plugins.as_ref(),
        log: log.clone(),
        mail: mail.clone(),
    })
}

/// What the drawing gives to those who show it, at the frame rate of the settings.
fn feed(settings: &Settings, publisher: &Publisher) -> Feed {
    let rate = Rate::default();
    rate.set(settings.target_frame_rate);
    Feed {
        frames: SharedFrames::new(),
        scenes: publisher.scenes.clone(),
        meters: Meters::default(),
        rate,
    }
}

impl Engine {
    /// Starts the sources of the sensors and then the thread that draws.
    pub(super) fn start(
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
        let publisher = Publisher::new(state.store.dir().assets_root(), log.clone());
        let feed = feed(settings, &publisher);
        let studio = Studio::default();
        let plugins = plugins(wiring, state, &sensors, log, mail);
        let painting = Painting {
            plugins: plugins.images(),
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
            plugins,
            sensors,
            history,
        })
    }
}
