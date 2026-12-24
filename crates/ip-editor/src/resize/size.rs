//! Which properties hold the size of each kind of item.

use ip_dotnet::math::{round_even, to_i32};
use ip_model::{DisplayItem, ImageProperties, TextStyle};

use super::Handle;

/// The sides of an item that can change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Axes {
    Both,
    /// Width alone: the text family and, along its direction, a guide.
    Width,
}

impl Axes {
    pub(super) fn offers(self, handle: Handle) -> bool {
        self == Self::Both || handle.direction().1 == 0
    }
}

fn image(item: &DisplayItem) -> Option<&ImageProperties> {
    match item {
        DisplayItem::Image(it) => Some(&it.image),
        DisplayItem::SensorImage(it) => Some(&it.image),
        DisplayItem::HttpImage(it) => Some(&it.image),
        _ => None,
    }
}

fn text(item: &DisplayItem) -> Option<&TextStyle> {
    match item {
        DisplayItem::Text(it) => Some(&it.style),
        DisplayItem::Sensor(it) => Some(&it.style),
        DisplayItem::Clock(it) => Some(&it.style),
        DisplayItem::Calendar(it) => Some(&it.style),
        _ => None,
    }
}

/// `None` for a table, whose size comes from its columns and rows, a group and an item
/// that is kept as it is.
pub(super) fn axes(item: &DisplayItem) -> Option<Axes> {
    if let Some(image) = image(item) {
        return (image.scale > 0).then_some(Axes::Both);
    }
    match item {
        DisplayItem::Shape(_)
        | DisplayItem::Graph(_)
        | DisplayItem::Bar(_)
        | DisplayItem::Donut(_)
        | DisplayItem::Gauge(_) => Some(Axes::Both),
        DisplayItem::Guide(_) => Some(Axes::Width),
        other => text(other).map(|_| Axes::Width),
    }
}

/// How far the glow of a text widens its bounds on every side.
pub(super) fn glow(item: &DisplayItem) -> f64 {
    let lit = text(item).filter(|style| style.glow_enabled);
    lit.map_or(0.0, |style| f64::from(style.glow_radius.max(0)))
}

/// Whether the position of the item is its center rather than its top left corner.
pub(super) fn is_centered(item: &DisplayItem) -> bool {
    matches!(item, DisplayItem::Guide(_))
}

fn pixels(length: f64) -> i32 {
    to_i32(round_even(length)).max(1)
}

/// The stored side of an image shown `length` pixels long, and what it then shows.
fn scaled(length: f64, scale: i32) -> (i32, f64) {
    let stored = pixels(length * 100.0 / f64::from(scale));
    (stored, f64::from(stored) * f64::from(scale) / 100.0)
}

fn set_image(image: &mut ImageProperties, wanted: (f64, f64), changed: (bool, bool)) -> (f64, f64) {
    let (mut width, mut height) = wanted;
    if changed.0 {
        (image.width, width) = scaled(width, image.scale);
    }
    if changed.1 {
        (image.height, height) = scaled(height, image.scale);
    }
    (width, height)
}

/// A donut stays round: the side that changed most changes the width, from which the
/// radius comes.
fn donut_radius(wanted: (f64, f64), changed: (bool, bool), (width, height): (i32, i32)) -> i32 {
    let by = |length: f64, old: i32, on: bool| {
        let by = length - f64::from(old);
        if on { by } else { 0.0 }
    };
    let dx = by(wanted.0, width, changed.0);
    let dy = by(wanted.1, height, changed.1);
    let side = f64::from(width) + if dx.abs() >= dy.abs() { dx } else { dy };
    to_i32((side / 2.0).round()).max(1)
}

fn set(target: &mut i32, length: f64, changed: bool) {
    if changed {
        *target = pixels(length);
    }
}

/// Writes the size the item should be shown at, only on the sides that changed, and
/// gives the size that results.
pub(super) fn set_size(
    item: &mut DisplayItem,
    wanted: (f64, f64),
    changed: (bool, bool),
) -> (f64, f64) {
    let (width, height) = wanted;
    let (wider, taller) = changed;
    match item {
        DisplayItem::Image(it) => return set_image(&mut it.image, wanted, changed),
        DisplayItem::SensorImage(it) => return set_image(&mut it.image, wanted, changed),
        DisplayItem::HttpImage(it) => return set_image(&mut it.image, wanted, changed),
        DisplayItem::Shape(it) => {
            set(&mut it.width, width, wider);
            set(&mut it.height, height, taller);
        }
        DisplayItem::Graph(it) => {
            set(&mut it.chart.width, width, wider);
            set(&mut it.chart.height, height, taller);
        }
        DisplayItem::Bar(it) => {
            set(&mut it.chart.width, width, wider);
            set(&mut it.chart.height, height, taller);
        }
        DisplayItem::Donut(it) => {
            let old = (it.chart.width, it.chart.height);
            let side = donut_radius(wanted, changed, old).saturating_mul(2);
            (it.chart.width, it.chart.height) = (side, side);
            return (f64::from(side), f64::from(side));
        }
        // A gauge takes its own size only with both sides set.
        DisplayItem::Gauge(it) => (it.width, it.height) = (pixels(width), pixels(height)),
        DisplayItem::Guide(it) => set(&mut it.length, width, wider),
        other => {
            if let Some(style) = other.style_mut() {
                set(&mut style.width, width, wider);
            }
        }
    }
    wanted
}
