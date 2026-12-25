//! The program with its windows, from the claim of the data folder to the end.

use std::io;
use std::sync::PoisonError;
use std::time::{Duration, SystemTime};

use ip_model::{Profiles, Settings};
use ip_overlay::{Listener, OverlayError, Overlays};
use ip_store::{DataDir, Store};
use ip_ui::{AppState, Warning};

use super::Wiring;
use super::claim::{Number, claim_data};
use crate::AppError;
use crate::logging::{Level, Limits, Log};
use crate::mail::{Inbox, Mail};
use crate::program::{Ended, Opening, Program};
use crate::session::{Forward, Grip};
use crate::startup::{self, Mode};

const SOURCE: &str = "program";
/// For the console to have the last lines.
const CONSOLE_WAIT: Duration = Duration::from_millis(500);

/// The events of the program: who tells them and who hears them ([`crate::mailbox`]).
pub type Channel = (Mail, Inbox);

/// What was read at the start.
struct Start {
    store: Store,
    settings: Settings,
    /// Made up in the place of a damaged file, which they are not to be written over.
    settings_made_up: bool,
    profiles: Profiles,
    /// What the user is to be told of the files read.
    warnings: Vec<Warning>,
    log: Log,
}

/// The log of the run. The process of the program also echoes it to the console and
/// reports its panics.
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

fn read(wiring: &Wiring) -> Result<(Start, Number), AppError> {
    let (store, first) = startup::open_store(&wiring.folders)?;
    // Only now: a log written before the first run would stop the copy.
    let log = log_of(wiring, store.dir());
    // Only here, where the folder has been checked: for a second start, which finds no
    // number before this.
    if let Err(error) = ip_platform::record_process(store.dir()) {
        log.warning(SOURCE, &format!("process number not written: {error}"));
    }
    let number = Number {
        data: store.dir().clone(),
        log: log.clone(),
    };
    let version = env!("CARGO_PKG_VERSION");
    let data = wiring.folders.data.display();
    let started = format!("infopanel-rs {version}, data in {data}, {first:?}");
    log.info(SOURCE, &started);
    // Before anything is started. A test is not given the job: it would be that of the
    // whole test.
    if wiring.owns_process
        && let Err(error) = ip_platform::end_children_with_the_program()
    {
        log.warning(SOURCE, &error.to_string());
    }
    // Seen only on a Windows that does not offer the policy: no test reaches this line.
    if let Some(why) = ip_platform::junctions_followed() {
        log.warning(SOURCE, why);
    }
    startup::tidy(&store, &log)?;
    let mut warnings = Vec::new();
    let settings = startup::settings_telling(&store, Mode::Run, &log, &mut warnings)?;
    // A missing file has just been written; a damaged one was moved away.
    let settings_made_up = !store.dir().settings().is_file();
    let profiles = startup::profiles_telling(&store, Mode::Run, &log, &mut warnings)?;
    startup::damaged_list(&store, &log, &mut warnings);
    if let Some(selected) = startup::initial_profile(&profiles) {
        log.info(SOURCE, &format!("selected profile: {:?}", selected.name));
    }
    let start = Start {
        store,
        settings,
        settings_made_up,
        profiles,
        warnings,
        log,
    };
    Ok((start, number))
}

fn serve<W, I>(
    wiring: &Wiring,
    start: Start,
    (mail, inbox): Channel,
    windows: W,
    interface: I,
    started: SystemTime,
) -> Result<(), AppError>
where
    W: FnOnce(Box<dyn Listener>) -> Result<Overlays, OverlayError>,
    I: FnOnce(AppState, Program) -> Result<(), AppError>,
{
    let grip = Grip::default();
    let overlays = match windows(Box::new(Forward::new(mail.clone(), grip.clone()))) {
        Ok(overlays) => Some(overlays),
        // The main window works without them.
        Err(error @ OverlayError::Unsupported) => {
            start.log.warning(SOURCE, &error.to_string());
            None
        }
        Err(error) => return Err(error.into()),
    };
    let ended = Ended::default();
    let opening = Opening {
        store: start.store,
        settings: start.settings,
        settings_made_up: start.settings_made_up,
        profiles: start.profiles,
        warnings: start.warnings,
        log: start.log,
        mail,
        inbox,
        overlays,
        grip,
        ended: ended.clone(),
        started,
    };
    let (state, program) = Program::open(wiring, opening)?;
    interface(state, program)?;
    let failed = ended.lock().unwrap_or_else(PoisonError::into_inner).take();
    failed.map_or(Ok(()), Err)
}

/// Runs the program until it is asked to end. `windows` starts the thread of the overlay
/// windows ([`Overlays::start`]) and `interface` shows the main window until it closes
/// ([`ip_ui::run`]); the tests give their own.
///
/// The threads: this one, the main one, has the main window and the [`Program`] behind
/// it; the overlay windows have theirs, which only reads the frames; the drawing has
/// one, which alone draws; the sensors and the single instance have their own.
pub fn run_window<W, I>(
    wiring: &Wiring,
    events: Channel,
    windows: W,
    interface: I,
) -> Result<(), AppError>
where
    W: FnOnce(Box<dyn Listener>) -> Result<Overlays, OverlayError>,
    I: FnOnce(AppState, Program) -> Result<(), AppError>,
{
    run_moved(wiring, None, events, windows, interface)
}

/// [`run_window`], saying in the log why the current folder was not changed, if it was
/// to be and was not.
pub(super) fn run_moved<W, I>(
    wiring: &Wiring,
    stayed: Option<io::Error>,
    events: Channel,
    windows: W,
    interface: I,
) -> Result<(), AppError>
where
    W: FnOnce(Box<dyn Listener>) -> Result<Overlays, OverlayError>,
    I: FnOnce(AppState, Program) -> Result<(), AppError>,
{
    // Taken before anything is logged: the Logs page shows the run from here.
    let started = SystemTime::now();
    // Held until the end.
    let _instance = claim_data(wiring, events.0.clone())?;
    // Dropped before the claim on every way out, so that a request meets nobody.
    let events = events;
    let (start, number) = read(wiring)?;
    let log = start.log.clone();
    if let Some(error) = stayed {
        startup::not_changed(&error, &log);
    }
    let ran = serve(wiring, start, events, windows, interface, started);
    if let Err(error) = &ran {
        log.write(Level::Fatal, SOURCE, &error.to_string());
    }
    drop(number);
    log.settle(CONSOLE_WAIT);
    ran
}
