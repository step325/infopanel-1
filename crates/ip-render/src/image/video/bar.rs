//! The control bar of a video (`PanelDraw.Draw` and `CreateVideoOverlay`): a strip 40
//! pixels high along the side of the picture that is at the bottom, always upright.
//!
//! Odd parts kept: at half a turn the two rotations cancel and the bar ends up along the
//! top, and a rotation the interface does not offer, past half a turn, gets a bar as
//! wide as the picture before the turn.

mod face;

use std::time::Duration;

use skia_safe::{Canvas, FontMgr, Point, Rect};

use crate::RenderError;
use crate::image::draw::{self, Placement};
use crate::surface::Surface;

const HEIGHT: i32 = 40;
/// Far wider than any screen; a file may ask for any width.
const WIDEST: i32 = 16 * 1024;

/// What the bar of one frame says.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Bar {
    /// Instant of the video shown.
    pub(crate) position: Duration,
    /// Length of the video, zero for a live one or one that does not say.
    pub(crate) duration: Duration,
    /// Frames per second of the video.
    pub(crate) frame_rate: f64,
    /// Volume, in percent: it only chooses the icon, there is no sound.
    pub(crate) volume: i32,
    /// Frames are coming.
    pub(crate) playing: bool,
}

/// The multiple of a right angle nearest to `rotation`, ties to the even one.
fn quadrant(rotation: i32) -> i32 {
    let turns = f64::from(rotation as f32 / 90.0).round_ties_even();
    (turns as i32).saturating_mul(90)
}

/// Where the strip starts, from the middle of the picture, once the canvas is turned.
fn corner(quadrant: i32, width: f32, height: f32) -> Point {
    let strip = HEIGHT as f32;
    match quadrant {
        90 | -90 => Point::new(-height / 2.0, width / 2.0 - strip),
        180 | -180 => Point::new(-width / 2.0, -height / 2.0),
        _ => Point::new(-width / 2.0, height / 2.0 - strip),
    }
}

/// Draws the bar over the picture at `place`. `utc_millis` moves the live colors.
pub(crate) fn draw(
    canvas: &Canvas,
    fonts: &FontMgr,
    place: &Placement,
    bar: &Bar,
    utc_millis: i64,
) -> Result<(), RenderError> {
    let quadrant = quadrant(place.rotation);
    let side = match quadrant {
        90 | -90 => place.height,
        _ => place.width,
    };
    if side <= 0 {
        return Ok(());
    }
    let mut strip = Surface::new(side.min(WIDEST), HEIGHT)?;
    let drawn_width = strip.size().0 as f32;
    face::draw(strip.canvas(), fonts, drawn_width, bar, utc_millis)?;
    let image = strip.image();
    let (width, height) = (place.width as f32, place.height as f32);
    let corner = corner(quadrant, width, height);
    let size = (image.width() as f32, image.height() as f32);
    canvas.save();
    canvas.translate((place.x as f32 + width / 2.0, place.y as f32 + height / 2.0));
    canvas.rotate(place.rotation as f32, None);
    canvas.rotate(-(quadrant as f32), None);
    let target = Rect::from_xywh(corner.x, corner.y, size.0, size.1);
    draw::stretched(canvas, &image, target);
    canvas.restore();
    Ok(())
}

#[cfg(test)]
#[path = "bar_tests.rs"]
mod tests;
