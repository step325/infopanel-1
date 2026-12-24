//! Images, SVG, gauges, animations and plugin images against the PNG
//! `tools/oracle/images` draws with the original `LockedImage`, `DrawImage`, `FillRectangle`,
//! `CanvasExtensions.DrawPicture` and the image and gauge branches of `PanelDraw`.
//!
//! Animations and plugin images are identical. The other scenes differ only on edges. A
//! raster picture that is turned or resized has those of the two builds of Skia
//! (`engine.rs`). An SVG is drawn by `resvg` in its helper and not by the Skia of
//! `Svg.Skia`: the edges of its curves and letters are antialiased differently, and a
//! turned one is a turned picture, soft on every edge, where the original turns the
//! shapes. The budgets are what was measured plus a fifth.

#![allow(clippy::unwrap_used, clippy::print_stdout)]

mod chart_common;
mod common;
mod image_common;

use std::fs;
use std::sync::Arc;
use std::time::Duration;

use chart_common::{number, snapshot};
use common::{Budget, context, data_in, mismatch, rows_in};
use image_common::{assets, svg_reader};
use ip_eval::Locale;
use ip_model::{DisplayItem, Profile, read_display_items};
use ip_render::{FrameContext, Pixels, PluginFrame, PluginImageSource, Rendered, Renderer};
use ip_sensors::{Snapshot, Value};

/// Scene, pixels allowed over the tolerance and worst channel allowed. Scenes not listed
/// must be identical to the reference.
const BUDGETS: [(&str, usize, u8); 7] = [
    ("stills", 9, 8),
    ("halved", 50, 36),
    ("svg", 1206, 63),
    ("gauge", 170, 48),
    ("features", 254, 138),
    ("natural", 28, 30),
    ("faithful", 1048, 141),
];

const TIME: Duration = Duration::from_secs(20);

/// The cell of the picture `i` of the scene `faithful`: 40 by 30, five to a row.
fn lit(pixels: &Pixels, i: usize) -> Option<[usize; 4]> {
    let (left, top) = (4 + 44 * (i % 5), 4 + 34 * (i / 5));
    let width = pixels.width() as usize;
    let places = (top..top + 30).flat_map(|y| (left..left + 40).map(move |x| (x, y)));
    // Brighter than the background.
    let lit = places.filter(|&(x, y)| pixels.data()[(y * width + x) * 4 + 2] > 100);
    lit.fold(None, |found, (x, y)| {
        let [l, t, r, b] = found.unwrap_or([x, y, x, y]);
        Some([l.min(x), t.min(y), r.max(x), b.max(y)])
    })
}

/// How many pixels of the cell of the picture `i` are far from those of the oracle.
fn far(reference: &Pixels, actual: &Pixels, i: usize) -> usize {
    let (left, top) = (4 + 44 * (i % 5), 4 + 34 * (i / 5));
    let width = reference.width() as usize;
    let places = (top..top + 30).flat_map(|y| (left..left + 40).map(move |x| (y * width + x) * 4));
    let apart = places.filter(|&at| {
        let pair = |c: usize| reference.data()[at + c].abs_diff(actual.data()[at + c]);
        (0..4).any(|c| pair(c) > 24)
    });
    apart.count()
}

/// The plugin of the oracle: 20 by 10 premultiplied RGBA.
struct Camera;

impl PluginImageSource for Camera {
    fn frame(&self, plugin: &str, image: &str, pixels: &mut Vec<u8>) -> PluginFrame {
        if (plugin, image) != ("lab", "camera") {
            return PluginFrame::Unknown;
        }
        pixels.clear();
        for y in 0..10_u32 {
            for x in 0..20_u32 {
                let a = 55 + x * 10;
                let premultiplied = [x * 12, y * 25, 128].map(|channel| (channel * a / 255) as u8);
                pixels.extend_from_slice(&premultiplied);
                pixels.push(a as u8);
            }
        }
        PluginFrame::Picture {
            width: 20,
            height: 10,
        }
    }
}

fn sensors() -> Arc<Snapshot> {
    let text = |id: &str| Value::Text(format!("plugin-image://lab/{id}").into());
    snapshot([
        ("full".to_owned(), number(100.0)),
        ("camera".to_owned(), text("camera")),
        ("ghost".to_owned(), text("ghost")),
    ])
}

fn render_at(
    renderer: &mut Renderer,
    profile: &Profile,
    items: &[DisplayItem],
    context: &mut FrameContext<'_>,
    millis: u64,
) -> Rendered {
    context.charts.now = Duration::from_millis(millis);
    renderer.render(profile, items, context).unwrap()
}

/// Draws a scene as the oracle does: everything loaded, at the time the row says.
fn render(row: &[String], snapshot: &Snapshot) -> Pixels {
    let profile = Profile {
        width: common::full(&row[2], &row[5]),
        height: common::full(&row[3], &row[5]),
        background_color: row[4].clone(),
        ..Profile::default()
    };
    let bytes = fs::read(data_in("images", &format!("{}.xml", row[1]))).unwrap();
    let mut items = read_display_items(&bytes).unwrap();
    items.normalize();
    let locale = Locale::INVARIANT;
    let mut frame_context = context(snapshot, &locale);
    frame_context.scale = common::number(&row[5]);
    let mut renderer = Renderer::new();
    renderer.set_assets_folder(assets());
    renderer.set_svg_reader(svg_reader());
    renderer.set_plugin_images(Box::new(Camera));
    // The files and the sizes of the SVG are loaded first, by items of their own: an SVG
    // shown at another size than its own is drawn at it when first shown, and the
    // needles of the scene must not have moved by then.
    let mut others = read_display_items(&bytes).unwrap();
    others.normalize();
    for _ in 0..2 {
        render_at(
            &mut renderer,
            &profile,
            &others.items,
            &mut frame_context,
            0,
        );
        assert!(renderer.wait_for_images(TIME));
    }
    let mut draw = |renderer: &mut Renderer, millis: u64| {
        render_at(renderer, &profile, &items.items, &mut frame_context, millis)
    };
    draw(&mut renderer, 0);
    assert!(renderer.wait_for_images(TIME));
    // The animations start when their file arrives; the needle of a gauge has been
    // moving since the first frame.
    if row[1] != "gauge" {
        draw(&mut renderer, 0);
    }
    let rendered = draw(&mut renderer, common::number(&row[6]));
    assert!(rendered.failures.is_empty(), "{:?}", rendered.failures);
    Pixels::from_frame(&rendered.frame).unwrap()
}

#[test]
fn every_image_scene_looks_like_the_oracle_observed() {
    let snapshot = sensors();
    let mut failed = Vec::new();
    for row in rows_in("images", "scenes.tsv") {
        let name = &row[0];
        let actual = render(&row, &snapshot);
        let found = BUDGETS.iter().find(|(scene, ..)| scene == name);
        let &(_, pixels, max_delta) = found.unwrap_or(&("", 0, 2));
        let budget = Budget { pixels, max_delta };
        failed.extend(mismatch("images", name, &actual, budget));
    }
    assert!(failed.is_empty(), "scenes that differ: {failed:?}");
}

/// The budget of the scene would let a text move by some pixels: this does not. A side
/// of a letter drawn as an outline may light one pixel more or less.
#[test]
fn every_svg_is_where_the_original_puts_it_observed() {
    let row = rows_in("images", "scenes.tsv")
        .into_iter()
        .find(|row| row[0] == "faithful")
        .unwrap();
    let actual = render(&row, &sensors());
    let reference = fs::read(data_in("images", "faithful.png")).unwrap();
    let reference = Pixels::from_png(&reference).unwrap();
    for i in 0..27 {
        let near = match (lit(&reference, i), lit(&actual, i)) {
            (Some(a), Some(b)) => a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 1),
            (a, b) => a == b,
        };
        let found = (lit(&reference, i), lit(&actual, i));
        assert!(near, "picture {i}: {found:?}");
    }
    // What the original leaves unread does not move anything: the colors tell it.
    for i in 20..27 {
        let other = far(&reference, &actual, i);
        assert!(other <= 8, "picture {i}: {other} pixels of another color");
    }
}
