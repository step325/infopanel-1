//! The pictures of the interface: the previews of the cards, three at a time every half
//! second (`ProfilePreviewCoordinator`, CFG-54), and those of the property panels.

mod rules;
#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};
use std::time::Duration;

use ip_frame::Frame;
use ip_model::{DisplayItem, Guid, Profile};
use ip_render::{AskedPictures, Decorations, Renderer};
use ip_ui::{PREVIEW_SIZE, Thumbnail};

use rules::{Rotation, element, fit};

use super::guard::Panics;
use super::{Painting, Readings, context};
use crate::scenes::Scene;

/// A picture of a panel is followed this often, for videos and animations.
const FOLLOW: Duration = Duration::from_millis(100);

/// What the drawing thread remembers of the pictures.
#[derive(Default)]
pub(super) struct Pictures {
    rotation: Rotation,
    /// The cards that have a preview.
    drawn: HashSet<Guid>,
    /// What the preview of each profile last asked for, kept between two of its turns
    /// (`TouchProfileImages`).
    asked: HashMap<Guid, AskedPictures>,
    followed_at: Option<Duration>,
    /// The latest picture of each panel.
    shown: HashMap<Thumbnail, Frame>,
    /// Those whose drawing panicked, not tried again.
    broken: HashSet<Thumbnail>,
}

/// The card of a profile, at the size it is shown.
fn preview(
    painting: &Painting,
    renderer: &mut Renderer,
    scene: &Scene,
    now: Duration,
) -> Option<Frame> {
    let profile = &scene.profile;
    let snapshot = painting.sensors.snapshot();
    let readings = Readings {
        snapshot: &snapshot,
        locale: &painting.locale,
        history: &painting.history,
    };
    let mut context = context(&readings, now, painting.rate.get(), true);
    context.scale = fit(profile.width as f32, profile.height as f32, PREVIEW_SIZE);
    let items = &scene.items;
    let decorations = Decorations::default();
    let drawn = renderer.render_decorated(profile, items, &context, &decorations);
    drawn.ok().map(|rendered| rendered.frame)
}

/// The picture of a panel; `None` while what it shows is not loaded.
fn thumbnail(
    painting: &Painting,
    renderer: &mut Renderer,
    wanted: &Thumbnail,
    now: Duration,
) -> Option<Frame> {
    let snapshot = painting.sensors.snapshot();
    let readings = Readings {
        snapshot: &snapshot,
        locale: &painting.locale,
        history: &painting.history,
    };
    let mut context = context(&readings, now, painting.rate.get(), true);
    let item = element(&wanted.source);
    let id = item.base.id;
    let items = [DisplayItem::Image(item)];
    let mut profile = Profile {
        guid: wanted.profile,
        width: 1,
        height: 1,
        background_color: "#00000000".to_owned(),
        ..Profile::default()
    };
    let size = renderer.measure(&profile, &items, &context).ok()?;
    let size = size.get(&id);
    let (width, height) = size.map_or((0.0, 0.0), |size| {
        (size.right - size.left, size.bottom - size.top)
    });
    if width < 1.0 || height < 1.0 {
        // Drawing is what asks for it to be loaded.
        drop(renderer.render(&profile, &items, &context));
        return None;
    }
    context.scale = fit(width, height, wanted.size);
    (profile.width, profile.height) = (width.ceil() as i32, height.ceil() as i32);
    let rendered = renderer.render(&profile, &items, &context).ok()?;
    Some(rendered.frame)
}

impl Pictures {
    /// Draws what is due among what the interface wants, and leaves it on the desk.
    /// `false` when a picture panicked: the renderer is not to be trusted.
    pub(super) fn round(
        &mut self,
        painting: &Painting,
        renderer: &mut Renderer,
        panics: &mut Panics<Scene>,
        now: Duration,
    ) -> bool {
        let (cards, panels) = {
            let desk = painting.studio.lock();
            (desk.previews.clone(), desk.thumbnails.clone())
        };
        self.drawn.retain(|card| cards.contains(card));
        self.keep(painting, renderer, &cards, now);
        let mut sound = true;
        for card in self.rotation.due(&cards, &self.drawn, now) {
            let Some(scene) = painting.scenes.get(card) else {
                continue;
            };
            let mut made = None;
            let draw = || {
                renderer.start_noting();
                made = preview(painting, renderer, &scene, now);
            };
            let outcome = panics.guard(card, &scene, now, draw);
            sound &= !outcome.panicked;
            self.asked.insert(card, renderer.take_noted());
            if let Some(frame) = made {
                self.drawn.insert(card);
                painting.studio.lock().made_previews.insert(card, frame);
                painting.mail.wake();
            }
        }
        sound && self.follow(painting, renderer, &panels, now)
    }

    /// While cards are on the screen, the pictures of every profile once drawn stay,
    /// shown or not: with many of them a turn comes later than a picture is dropped.
    fn keep(
        &mut self,
        painting: &Painting,
        renderer: &mut Renderer,
        cards: &[Guid],
        now: Duration,
    ) {
        self.asked
            .retain(|profile, _| painting.scenes.get(*profile).is_some());
        if !cards.is_empty() {
            for pictures in self.asked.values() {
                renderer.keep_pictures(pictures, now);
            }
        }
    }

    fn follow(
        &mut self,
        painting: &Painting,
        renderer: &mut Renderer,
        panels: &[Thumbnail],
        now: Duration,
    ) -> bool {
        self.shown.retain(|shown, _| panels.contains(shown));
        if self.followed_at.is_some_and(|at| now < at + FOLLOW) {
            return true;
        }
        self.followed_at = Some(now);
        for wanted in panels {
            if self.broken.contains(wanted) {
                continue;
            }
            let mut made = None;
            let draw = || made = thumbnail(painting, renderer, wanted, now);
            let (drawn, report) = crate::crash::caught(true, draw);
            if drawn.is_err() {
                let report = report.unwrap_or_default();
                let why = format!("a picture of a panel failed to draw; {report}");
                painting.log.error("drawing", &why);
                self.broken.insert(wanted.clone());
                return false;
            }
            let Some(frame) = made else {
                continue;
            };
            let old = self.shown.get(wanted);
            if old.is_some_and(|old| old.data() == frame.data()) {
                continue;
            }
            self.shown.insert(wanted.clone(), frame.clone());
            let mut desk = painting.studio.lock();
            desk.made_thumbnails.insert(wanted.clone(), frame);
            drop(desk);
            painting.mail.wake();
        }
        true
    }
}
