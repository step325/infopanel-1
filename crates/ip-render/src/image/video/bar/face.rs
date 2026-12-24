//! What is on the strip of the bar: shade, progress line, times or `LIVE`, the icon of
//! the volume and the frame rate.

use ip_dotnet::{Culture, NumberFormat, format_number, format_time_span_clock};
use skia_safe::gradient::{Colors, Gradient, Interpolation, shaders};
use skia_safe::{Canvas, Color, Color4f, Font, FontMgr, FontStyle, Point, Rect, TileMode};

use super::{Bar, HEIGHT};
use crate::RenderError;
use crate::paint::{fill, smooth, stroke};

const LEFT: f32 = 12.0;
const LINE_Y: f32 = 12.0;
const LINE_HEIGHT: f32 = 3.0;
const BASELINE: f32 = 32.0;
const RED: u32 = 0xFFFF_0000;
const PALE: u32 = 0xCCFF_FFFF;
/// The colors that run along the line of a live video.
const LIVE: [u32; 9] = [
    0xFFCC_0000,
    RED,
    0xFFFF_3333,
    0xFFFF_6600,
    0xFFFF_9900,
    0xFFFF_6600,
    0xFFFF_3333,
    RED,
    0xFFCC_0000,
];

fn gradient(
    ends: (Point, Point),
    colors: &[u32],
    places: &[f32],
    mode: TileMode,
) -> Option<skia_safe::Shader> {
    let colors: Vec<Color4f> = colors.iter().map(|&c| Color::new(c).into()).collect();
    let colors = Colors::new(&colors, Some(places), mode, None);
    let gradient = Gradient::new(colors, Interpolation::default());
    shaders::linear_gradient(ends, &gradient, None)
}

/// Black that thickens toward the bottom.
fn shade(canvas: &Canvas, width: f32) {
    let ends = (Point::new(0.0, 0.0), Point::new(0.0, HEIGHT as f32));
    let colors = [0x0000_0000, 0x4000_0000, 0x9000_0000];
    let mut paint = skia_safe::Paint::default();
    paint.set_shader(gradient(ends, &colors, &[0.0, 0.6, 1.0], TileMode::Clamp));
    canvas.draw_rect(Rect::from_xywh(0.0, 0.0, width, HEIGHT as f32), &paint);
}

fn line(canvas: &Canvas, length: f32, paint: &skia_safe::Paint) {
    let rect = Rect::from_xywh(LEFT, LINE_Y, length, LINE_HEIGHT);
    canvas.draw_round_rect(rect, 1.5, 1.5, paint);
}

/// The moving colors of a live video, once every 3 seconds of the clock.
fn running(canvas: &Canvas, length: f32, utc_millis: i64) {
    let time = utc_millis.rem_euclid(3000) as f32 / 3000.0;
    let wide = length * 2.0;
    let start = LEFT + (-wide + time * wide * 2.0);
    let ends = (Point::new(start, LINE_Y), Point::new(start + wide, LINE_Y));
    let places: [f32; 9] = std::array::from_fn(|at| at as f32 * 0.125);
    let mut paint = smooth();
    paint.set_shader(gradient(ends, &LIVE, &places, TileMode::Repeat));
    line(canvas, length, &paint);
}

/// The line, the part of it that has been played and the knob at its end.
fn progress(canvas: &Canvas, length: f32, bar: &Bar, utc_millis: i64) {
    line(canvas, length, &fill(Color::new(0x4DFF_FFFF)));
    let total = bar.duration.as_millis() as f64;
    let live = total == 0.0;
    let played = match live {
        true => 0.0,
        false => bar.position.as_millis() as f64 / total,
    };
    if !(live || played > 0.0) {
        return;
    }
    let done = match live {
        true => length,
        false => (f64::from(length) * played.min(1.0)) as f32,
    };
    if live && bar.playing {
        running(canvas, done, utc_millis);
    } else {
        line(canvas, done, &fill(Color::new(RED)));
    }
    if !live && played <= 1.0 {
        let knob = Point::new(LEFT + done, LINE_Y + LINE_HEIGHT / 2.0);
        canvas.draw_circle(knob, 5.0, &fill(Color::new(RED)));
        canvas.draw_circle(knob, 5.0, &stroke(Color::WHITE, 1.5));
    }
}

/// `SKTypeface.FromFamilyName` at this size.
fn font(fonts: &FontMgr, family: &str, style: FontStyle, size: f32) -> Result<Font, RenderError> {
    let face = fonts
        .legacy_make_typeface(Some(family), style)
        .or_else(|| fonts.legacy_make_typeface(None, style))
        .ok_or_else(|| RenderError::NoFont(family.to_owned()))?;
    Ok(Font::from_typeface(face, size))
}

pub(super) fn icon(volume: i32) -> &'static str {
    // `(int)(volume * 100)` of the `float` volume of the player.
    match (volume as f32 / 100.0 * 100.0) as i32 {
        0 => "\u{1F507}",
        percent if percent < 33 => "\u{1F508}",
        percent if percent < 66 => "\u{1F509}",
        _ => "\u{1F50A}",
    }
}

/// The times, or `LIVE`, and after them the icon of the volume.
fn left_text(canvas: &Canvas, fonts: &FontMgr, bar: &Bar) -> Result<(), RenderError> {
    let live = bar.duration.as_millis() == 0;
    let (text, font, color, icon_color) = if live {
        let text = match bar.playing {
            true => "LIVE".to_owned(),
            false => "CONNECTING..".to_owned(),
        };
        let font = font(fonts, "Segoe UI Symbol", FontStyle::bold(), 12.0)?;
        (text, font, RED, 0xFFFF_FF00)
    } else {
        let position = format_time_span_clock(bar.position);
        let text = format!("{position} / {}", format_time_span_clock(bar.duration));
        let font = font(fonts, "Segoe UI", FontStyle::normal(), 12.0)?;
        (text, font, PALE, 0xFFFF_FFFF)
    };
    canvas.draw_str(&text, (LEFT, BASELINE), &font, &fill(Color::new(color)));
    let (taken, _) = font.measure_str(&text, None);
    let emoji = self::font(fonts, "Segoe UI Emoji", FontStyle::normal(), 14.0)?;
    let at = (LEFT + taken + 10.0, BASELINE);
    let paint = fill(Color::new(icon_color));
    canvas.draw_str(icon(bar.volume), at, &emoji, &paint);
    Ok(())
}

/// Draws the strip, `width` pixels wide.
pub(super) fn draw(
    canvas: &Canvas,
    fonts: &FontMgr,
    width: f32,
    bar: &Bar,
    utc_millis: i64,
) -> Result<(), RenderError> {
    shade(canvas, width);
    let length = width - 2.0 * LEFT;
    progress(canvas, length, bar, utc_millis);
    left_text(canvas, fonts, bar)?;
    let format = NumberFormat::Fixed(Some(0));
    let rate = format_number(bar.frame_rate, &format, &Culture::INVARIANT);
    let text = format!("{rate} FPS");
    let font = font(fonts, "Segoe UI Symbol", FontStyle::normal(), 11.0)?;
    let paint = fill(Color::new(PALE));
    let (taken, _) = font.measure_str(&text, Some(&paint));
    let at = (LEFT + length - taken, BASELINE);
    canvas.draw_str(&text, at, &font, &paint);
    Ok(())
}
