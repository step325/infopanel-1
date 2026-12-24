//! The program with its windows, from the claim of the data folder to the end.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender};
use std::time::Duration;

use ip_model::{Profiles, Settings};
use ip_overlay::{Listener, OverlayError, Overlays};
use ip_render::SharedFrames;
use ip_sensors::{History, SensorStore};
use ip_store::{DataDir, Store};

use super::Wiring;
use super::claim::claim_data;
use crate::AppError;
use crate::drawing::Painting;
use crate::logging::{Level, Limits, Log};
use crate::scenes::{Scenes, load_shown};
use crate::service::Service;
use crate::session::{Event, Forward, Session};
use crate::sources::Sources;
use crate::startup::{self, Mode};

const SOURCE: &str = "program";
/// For the drawing thread to end.
const STOP_LIMIT: Duration = Duration::from_secs(5);
/// For the console to have the last lines.
const CONSOLE_WAIT: Duration = Duration::from_millis(500);

/// The events of the program: who tells them and who hears them.
pub type Channel = (Sender<Event>, Receiver<Event>);

/// What was read at the start.
struct Start {
    store: Store,
    settings: Settings,
    /// Made up in the place of a damaged file, which they are not to be written over.
    settings_made_up: bool,
    profiles: Profiles,
    log: Log,
}

/// What runs while the windows are open.
struct Services {
    drawing: Service,
    sources: Sources,
    scenes: Scenes,
    frames: SharedFrames,
}

fn log_of(wiring: &Wiring, data: &DataDir) -> Log {
    let logs = &wiring.folders.logs;
    let log = Log::in_data(data.clone(), logs, Limits::default());
    if !wiring.owns_process {
        return log;
    }
    let log = log.echoing(Level::Info);
    crate::crash::install(data.clone(), logs, log.clone());
    log
}

fn read(wiring: &Wiring) -> Result<Start, AppError> {
    let (store, first) = startup::open_store(&wiring.folders)?;
    // Only now: a log written before the first run would stop the copy.
    let log = log_of(wiring, store.dir());
    // Only here, where the folder has been checked: for a second start, which finds no
    // number before this.
    if let Err(error) = ip_platform::record_process(store.dir()) {
        log.warning(SOURCE, &format!("process number not written: {error}"));
    }
    let version = env!("CARGO_PKG_VERSION");
    let data = wiring.folders.data.display();
    let started = format!("infopanel-rs {version}, data in {data}, {first:?}");
    log.info(SOURCE, &started);
    // Seen only on a Windows that does not offer the policy: no test reaches this line.
    if let Some(why) = ip_platform::junctions_followed() {
        log.warning(SOURCE, why);
    }
    startup::tidy(&store, &log)?;
    let settings = startup::load_settings(&store, Mode::Run, &log)?;
    // A missing file has just been written; a damaged one was moved away.
    let settings_made_up = !store.dir().settings().is_file();
    let profiles = startup::load_profiles(&store, Mode::Run, &log)?;
    if let Some(selected) = startup::initial_profile(&profiles) {
        log.info(SOURCE, &format!("selected profile: {:?}", selected.name));
    }
    Ok(Start {
        store,
        settings,
        settings_made_up,
        profiles,
        log,
    })
}

/// The sensor sources and the drawing thread.
fn services(wiring: &Wiring, start: &Start) -> Result<Services, AppError> {
    let scenes = load_shown(&start.store, &start.profiles, &start.settings, &start.log)?;
    let Start {
        store,
        settings,
        log,
        ..
    } = start;
    let sensors = Arc::new(SensorStore::new());
    let interval = u64::try_from(settings.target_graph_update_rate).unwrap_or(0);
    let program = &wiring.folders.program;
    let sources = Sources::start(settings, program, wiring.demo_sensors, &sensors, log);
    let frames = SharedFrames::new();
    let painting = Painting {
        assets: store.dir().assets_root(),
        program: program.clone(),
        scenes: scenes.clone(),
        frames: frames.clone(),
        sensors,
        history: Arc::new(History::new(Duration::from_millis(interval))),
        locale: crate::tools::locale(log),
        frame_rate: settings.target_frame_rate,
        log: log.clone(),
    };
    let mut drawing = Service::new("drawing");
    drawing.start(move |cancel| painting.run(cancel))?;
    Ok(Services {
        drawing,
        sources,
        scenes,
        frames,
    })
}

fn serve<W>(wiring: &Wiring, start: Start, events: Channel, windows: W) -> Result<(), AppError>
where
    W: FnOnce(Box<dyn Listener>) -> Result<Overlays, OverlayError>,
{
    let (sender, heard) = events;
    let mut running = services(wiring, &start)?;
    let mut session = Session {
        overlays: windows(Box::new(Forward(sender)))?,
        store: start.store.clone(),
        profiles: start.profiles,
        scenes: running.scenes,
        frames: running.frames,
        frame_rate: u32::try_from(start.settings.target_frame_rate).unwrap_or(1),
        log: start.log.clone(),
        open: Default::default(),
        save_at: None,
        retry_in: Default::default(),
    };
    let served = session.show_active().and_then(|()| session.serve(&heard));
    // From here on another start gets no answer: it waits, and takes this one's place.
    drop(heard);
    start.log.info(SOURCE, "ending");
    session.finish();
    if let Err(error) = running.drawing.stop(STOP_LIMIT) {
        start.log.warning(SOURCE, &error.to_string());
    }
    running.sources.stop(&start.log);
    served?;
    if !start.settings_made_up {
        start.store.save_settings(&start.settings)?;
    }
    Ok(())
}

/// Runs the program until it is asked to end or its last window is closed. `windows`
/// starts the window thread: [`Overlays::start`] but in the tests.
pub fn run_window<W>(wiring: &Wiring, events: Channel, windows: W) -> Result<(), AppError>
where
    W: FnOnce(Box<dyn Listener>) -> Result<Overlays, OverlayError>,
{
    // Held until the end.
    let _instance = claim_data(wiring, events.0.clone())?;
    // Dropped before the claim on every way out, so that a request meets nobody.
    let events = events;
    let start = read(wiring)?;
    let log = start.log.clone();
    let ran = serve(wiring, start, events, windows);
    if let Err(error) = &ran {
        log.write(Level::Fatal, SOURCE, &error.to_string());
    }
    log.settle(CONSOLE_WAIT);
    ran
}
