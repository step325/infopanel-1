//! The drawing: one thread owns the surfaces and fonts of Skia and draws each profile
//! somebody looks at once, at the pace of its fastest consumer. Only bytes leave it.

mod guard;
mod report;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ip_eval::{Locale, TextContext};
use ip_overlay::{FrameSource, SourceFrame};
use ip_render::{ChartClock, Decorations, FrameContext, Renderer, SharedFrames, Subscription};
use ip_sensors::{History, SensorStore, Snapshot};

use crate::logging::Log;
use crate::network::HttpImages;
use crate::scenes::{Scene, Scenes};
use crate::service::Cancel;
use guard::Panics;
use report::Reports;

/// The longest sleep of the thread, so that it notices a request to end.
const IDLE: Duration = Duration::from_millis(100);

/// The guides are part of the look of a profile: the C# draws them on every window.
pub(crate) const DECORATIONS: Decorations<'static> = Decorations {
    guides: true,
    selection: None,
    hover_group: None,
    fps: None,
};

/// A renderer with the assets, the SVG helper beside the program and the network.
pub(crate) fn renderer(assets: PathBuf, program: &Path) -> Renderer {
    let mut renderer = Renderer::new();
    renderer.set_assets_folder(assets);
    let helper = format!("infopanel-svg{}", std::env::consts::EXE_SUFFIX);
    renderer.set_svg_reader(program.join(helper));
    renderer.set_network(Arc::new(HttpImages::new()));
    renderer
}

/// The values a frame is drawn from.
pub(crate) struct Readings<'a> {
    pub(crate) snapshot: &'a Snapshot,
    pub(crate) locale: &'a Locale,
    pub(crate) history: &'a History,
}

/// What a frame reads besides the profile.
pub(crate) fn context<'a>(
    readings: &Readings<'a>,
    now: Duration,
    frame_rate: i32,
    preview: bool,
) -> FrameContext<'a> {
    FrameContext {
        text: TextContext {
            snapshot: readings.snapshot,
            locale: readings.locale,
            now: crate::clock::local_now(),
        },
        utc_millis: crate::clock::utc_millis(),
        scale: 1.0,
        charts: ChartClock {
            history: readings.history,
            now,
            frame_rate,
            preview,
        },
    }
}

/// What the drawing thread works with.
pub(crate) struct Painting {
    pub(crate) assets: PathBuf,
    pub(crate) program: PathBuf,
    pub(crate) scenes: Scenes,
    pub(crate) frames: SharedFrames,
    pub(crate) sensors: Arc<SensorStore>,
    pub(crate) history: Arc<History>,
    pub(crate) locale: Locale,
    pub(crate) frame_rate: i32,
    pub(crate) log: Log,
}

impl Painting {
    fn draw(&self, renderer: &mut Renderer, scene: &Scene, now: Duration, said: &mut Reports) {
        let snapshot = self.sensors.snapshot();
        let readings = Readings {
            snapshot: &snapshot,
            locale: &self.locale,
            history: &self.history,
        };
        let context = context(&readings, now, self.frame_rate, false);
        match renderer.render_decorated(&scene.profile, &scene.items, &context, &DECORATIONS) {
            Ok(rendered) => {
                said.failures(&self.log, &scene.profile.name, &rendered.failures);
                self.frames.publish(scene.profile.guid, rendered.frame);
            }
            Err(error) => said.frame(&self.log, &scene.profile.name, &error),
        }
    }

    /// Draws until asked to end. The renderer is made here: it cannot change thread.
    pub(crate) fn run(self, cancel: Cancel) {
        let fresh = || renderer(self.assets.clone(), &self.program);
        let mut renderer = fresh();
        let mut said = Reports::default();
        let mut panics = Panics::default();
        let started = Instant::now();
        while !cancel.is_cancelled() {
            let now = started.elapsed();
            for profile in self.frames.due(now) {
                let Some(scene) = self.scenes.get(profile) else {
                    continue;
                };
                let draw = || self.draw(&mut renderer, &scene, now, &mut said);
                let outcome = panics.guard(profile, &scene, now, draw);
                if let Some(why) = outcome.say {
                    let name = &scene.profile.name;
                    self.log.error("drawing", &format!("{name:?}: {why}"));
                }
                if outcome.panicked {
                    // The panic may have left it half changed.
                    renderer = fresh();
                }
            }
            // A video nobody draws any more is stopped, with no frame to do it.
            renderer.drop_unused(started.elapsed());
            said.images(&self.log, renderer.take_image_errors());
            if !self.frames.wait_due(started.elapsed(), IDLE) {
                break;
            }
        }
    }
}

/// The frames of one profile, as a window asks for them.
pub(crate) struct ProfileSource(pub(crate) Subscription);

impl FrameSource for ProfileSource {
    fn poll(&mut self, now: Duration) -> Option<SourceFrame> {
        let found = self.0.poll(now)?;
        Some(SourceFrame {
            number: found.number,
            frame: found.frame,
        })
    }
}
