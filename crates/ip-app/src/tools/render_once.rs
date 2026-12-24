//! `--render-once`: one profile drawn into a PNG, with the readings of the moment.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use ip_eval::Locale;
use ip_model::{Profile, Settings};
use ip_render::{ItemFailure, Renderer};
use ip_sensors::{History, SensorStore};
use ip_store::Store;

use super::{locale, log_of};
use crate::AppError;
use crate::app::Wiring;
use crate::drawing::{DECORATIONS, Readings, context, renderer};
use crate::logging::Log;
use crate::redact::picture_not_loaded;
use crate::sources::Sources;
use crate::startup::{self, Mode, Scene};

const SOURCE: &str = "render";
/// For the sensors to say what they have: the helper takes a while to open the PC.
const SENSORS: Duration = Duration::from_secs(15);
/// For the pictures of the profile to be read or downloaded.
const PICTURES: Duration = Duration::from_secs(20);
/// Points of the invented history, so that the graphs of the demo have a line.
const DEMO_POINTS: u32 = 120;

struct Still<'a> {
    scene: &'a Scene,
    sensors: &'a SensorStore,
    history: History,
    locale: Locale,
    frame_rate: u32,
}

impl Still<'_> {
    /// Fills the charts of the demo, which a single picture would leave empty, and
    /// gives the time the picture is then taken at.
    fn demo_history(&self, renderer: &mut Renderer, interval: Duration) -> Duration {
        let snapshot = self.sensors.snapshot();
        let readings = self.readings(&snapshot);
        let first = context(&readings, Duration::ZERO, self.frame_rate, true);
        // The first frame tells the history which series the profile has.
        let scene = self.scene;
        drop(renderer.render_decorated(&scene.profile, &scene.items, &first, &DECORATIONS));
        let step = interval + Duration::from_millis(1);
        for point in 1..=DEMO_POINTS {
            self.history.sample_if_due(step * point, &snapshot);
        }
        step * (DEMO_POINTS + 1)
    }

    fn readings<'b>(&'b self, snapshot: &'b ip_sensors::Snapshot) -> Readings<'b> {
        Readings {
            snapshot,
            locale: &self.locale,
            history: &self.history,
        }
    }

    fn save(
        &self,
        renderer: &mut Renderer,
        now: Duration,
        output: &Path,
    ) -> Result<Vec<ItemFailure>, AppError> {
        let snapshot = self.sensors.snapshot();
        let readings = self.readings(&snapshot);
        let context = context(&readings, now, self.frame_rate, true);
        let scene = self.scene;
        Ok(renderer.save_png(
            &scene.profile,
            &scene.items,
            &context,
            &DECORATIONS,
            output,
            PICTURES,
        )?)
    }
}

fn found(store: &Store, wanted: &str, log: &Log) -> Result<Profile, AppError> {
    let profiles = startup::load_profiles(store, Mode::Tool, log)?;
    if let Some(profile) = startup::find_profile(&profiles, wanted) {
        return Ok(profile.clone());
    }
    let known = profiles.profiles.iter().filter_map(ip_model::Listed::known);
    let known: Vec<String> = known.map(|p| format!("{:?}", p.name)).collect();
    Err(AppError::UnknownProfile {
        wanted: wanted.to_owned(),
        known: known.join(", "),
    })
}

fn draw(
    wiring: &Wiring,
    assets: PathBuf,
    scene: &Scene,
    settings: &Settings,
    output: &Path,
    log: &Log,
) -> Result<(Renderer, Vec<ItemFailure>), AppError> {
    let sensors = Arc::new(SensorStore::new());
    let program = &wiring.folders.program;
    let sources = Sources::start(settings, program, wiring.demo_sensors, &sensors, log);
    sources.wait_settled(&sensors, SENSORS);
    let interval = u64::try_from(settings.target_graph_update_rate).unwrap_or(0);
    let interval = Duration::from_millis(interval);
    let still = Still {
        scene,
        sensors: &sensors,
        history: History::new(interval),
        locale: locale(log),
        frame_rate: u32::try_from(settings.target_frame_rate).unwrap_or(1),
    };
    let mut renderer = renderer(assets, program);
    let now = if wiring.demo_sensors {
        still.demo_history(&mut renderer, interval)
    } else {
        Duration::ZERO
    };
    let failures = still.save(&mut renderer, now, output);
    sources.stop(log);
    Ok((renderer, failures?))
}

/// Draws the profile called or identified by `wanted` into the PNG at `output`, and
/// says to `out` what could not be put into it.
pub fn render_once(
    wiring: &Wiring,
    wanted: &str,
    output: &Path,
    out: &mut dyn Write,
) -> Result<(), AppError> {
    let (store, _) = startup::open_store(&wiring.folders)?;
    let log = log_of(wiring, store.dir());
    let settings = startup::load_settings(&store, Mode::Tool, &log)?;
    let profile =
        found(&store, wanted, &log).inspect_err(|error| log.error(SOURCE, &error.to_string()))?;
    let scene = startup::load_scene(&store, &profile, Mode::Tool, &log)?;
    let assets = store.dir().assets_root();
    let (mut renderer, failures) = draw(wiring, assets, &scene, &settings, output, &log)?;
    let pictures = renderer.take_image_errors().into_iter();
    let pictures = pictures.map(|e| picture_not_loaded(&e));
    let elements = failures.into_iter();
    let elements = elements.map(|f| format!("element left out: {}: {}", f.name, f.error));
    for line in pictures.chain(elements) {
        log.warning(SOURCE, &line);
        writeln!(out, "{line}")?;
    }
    let (name, path) = (&profile.name, output.display());
    let (width, height) = (profile.width, profile.height);
    writeln!(out, "wrote {path}: {name:?}, {width}x{height}")?;
    Ok(())
}
