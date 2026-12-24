//! The drawing: one thread owns the surfaces and fonts of Skia and draws each profile
//! somebody looks at once, at the pace of its fastest consumer. Only bytes leave it.

mod guard;
mod marks;
mod measured;
mod pictures;
mod report;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ip_eval::{Locale, TextContext};
use ip_plugins::PluginImages;
use ip_render::{ChartClock, Decorations, FrameContext, Renderer, SharedFrames};
use ip_sensors::{History, SensorStore, Snapshot};

use crate::fps::{Meters, Rate};
use crate::logging::Log;
use crate::mail::Mail;
use crate::network::HttpImages;
use crate::plugins::Pictures as PluginPictures;
use crate::scenes::{Scene, Scenes};
use crate::service::Cancel;
use crate::studio::Studio;
use guard::Panics;
pub(crate) use marks::Marks;
use measured::LastMeasure;
use pictures::Pictures;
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
    frame_rate: u32,
    preview: bool,
) -> FrameContext<'a> {
    let frame_rate = i32::try_from(frame_rate).unwrap_or(i32::MAX);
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
    pub(crate) rate: Rate,
    pub(crate) meters: Meters,
    /// What the interface wants besides the windows.
    pub(crate) studio: Studio,
    /// Wakes the interface when there is something new for it.
    pub(crate) mail: Mail,
    pub(crate) log: Log,
    /// What the plugins draw.
    pub(crate) plugins: Arc<PluginImages>,
}

impl Painting {
    fn draw(
        &self,
        renderer: &mut Renderer,
        scene: &Scene,
        now: Duration,
        said: &mut Reports,
        measured: &mut LastMeasure,
    ) {
        let snapshot = self.sensors.snapshot();
        let readings = Readings {
            snapshot: &snapshot,
            locale: &self.locale,
            history: &self.history,
        };
        let context = context(&readings, now, self.rate.get(), false);
        let guid = scene.profile.guid;
        // The band and the marks are for the windows alone: the others get the frame
        // without them.
        let shows = scene.profile.show_fps;
        let (canvas, edited, marks) = {
            let desk = self.studio.lock();
            let marks = desk.marks.clone().filter(|marks| marks.profile == guid);
            (desk.canvas == Some(guid), desk.edited == Some(guid), marks)
        };
        let base = Decorations {
            fps: shows.then(|| self.meters.reading(guid)),
            ..DECORATIONS
        };
        let decorations = marks.as_ref().map_or(base, |marks| marks.over(base));
        let started = Instant::now();
        match renderer.render_for_windows(&scene.profile, &scene.items, &context, &decorations) {
            Ok((rendered, banded)) => {
                self.meters.drawn(guid, started.elapsed());
                said.failures(&self.log, &scene.profile.name, &rendered.failures);
                let changed = self.frames.publish_banded(guid, rendered.frame, banded);
                if changed && canvas {
                    self.mail.wake();
                }
            }
            Err(error) => said.frame(&self.log, &scene.profile.name, &error),
        }
        if edited {
            self.measure(renderer, scene, &context, measured);
        }
    }

    /// Draws until asked to end. The renderer is made here: it cannot change thread.
    pub(crate) fn run(self, cancel: Cancel) {
        let fresh = || {
            let mut renderer = renderer(self.assets.clone(), &self.program);
            let pictures = PluginPictures::new(self.plugins.clone());
            renderer.set_plugin_images(Box::new(pictures));
            renderer
        };
        let mut renderer = fresh();
        let mut said = Reports::default();
        let mut panics = Panics::default();
        let mut pictures = Pictures::default();
        let mut measured = None;
        let started = Instant::now();
        while !cancel.is_cancelled() {
            let now = started.elapsed();
            for stale in std::mem::take(&mut self.studio.lock().stale) {
                renderer.invalidate_image(&stale);
            }
            for profile in self.frames.due(now) {
                let Some(scene) = self.scenes.get(profile) else {
                    continue;
                };
                let draw = || self.draw(&mut renderer, &scene, now, &mut said, &mut measured);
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
            if !pictures.round(&self, &mut renderer, &mut panics, now) {
                renderer = fresh();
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
