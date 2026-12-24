//! What the two builds of Skia draw differently with no code of the program in between:
//! SkiaSharp 3.119.2 (Skia 119) in the oracle and `skia-safe` 0.159.0 (Skia 159) here make
//! the calls of `tools/oracle/charts/Control.cs`. This is where the budgets of `charts.rs`
//! come from: the edges of slanted and curved shapes.

#![allow(clippy::unwrap_used, clippy::print_stdout)]

mod common;

use std::fs;

use common::data_in;
use ip_render::{Pixels, compare};
use skia_safe::{
    AlphaType, Color, ColorType, ImageInfo, Paint, PaintStyle, PathBuilder, PathDirection, RRect,
    Rect, surfaces,
};

fn paint(style: PaintStyle) -> Paint {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(Color::WHITE);
    paint.set_style(style);
    paint.set_stroke_width(2.0);
    paint
}

fn draw() -> Pixels {
    let (width, height) = (300, 100);
    let info = ImageInfo::new(
        (width, height),
        ColorType::BGRA8888,
        AlphaType::Premul,
        None,
    );
    let mut surface = surfaces::raster(&info, None, None).unwrap();
    let canvas = surface.canvas();
    canvas.clear(Color::BLACK);
    let (fill, stroke) = (paint(PaintStyle::Fill), paint(PaintStyle::Stroke));
    let mut line = PathBuilder::new();
    line.move_to((2.0, 90.0));
    for i in 1..=40 {
        line.line_to(((2 + i * 4) as f32, (90 - i * 37 % 71) as f32));
    }
    canvas.draw_path(&line.detach(), &stroke);
    let mut ring = PathBuilder::new();
    ring.add_circle((220.0, 50.0), 40.0, PathDirection::CW);
    ring.add_circle((220.0, 50.0), 30.0, PathDirection::CCW);
    canvas.draw_path(&ring.detach(), &fill);
    let mut sector = PathBuilder::new();
    sector.arc_to(Rect::new(195.0, 25.0, 245.0, 75.0), 0.0, 122.4, false);
    sector.arc_to(Rect::new(205.0, 35.0, 235.0, 65.0), 122.4, -122.4, false);
    sector.close();
    canvas.draw_path(&sector.detach(), &fill);
    let mut outline = PathBuilder::new();
    let around = Rect::new(266.5, 10.5, 296.5, 90.5);
    outline.add_rrect(RRect::new_rect_xy(around, 12.0, 12.0), None, None);
    canvas.draw_path(&outline.detach(), &stroke);
    let mut data = vec![0; (width * height * 4) as usize];
    assert!(surface.read_pixels(&info, &mut data, width as usize * 4, (0, 0)));
    Pixels::new(width as u32, height as u32, data).unwrap()
}

#[test]
fn bare_slanted_and_curved_shapes_differ_on_their_edges_observed() {
    let reference = fs::read(data_in("charts", "control.png")).unwrap();
    let reference = Pixels::from_png(&reference).unwrap();
    let comparison = compare(&reference, &draw(), 2).unwrap();
    println!(
        "control: max {}, mean {:.4}, over tolerance {}",
        comparison.max_delta, comparison.mean_delta, comparison.different
    );
    // Measured: 41 and 2007. The budgets of the charts rest on these not growing.
    assert!(comparison.max_delta <= 48, "{}", comparison.max_delta);
    assert!(comparison.different <= 2400, "{}", comparison.different);
}
