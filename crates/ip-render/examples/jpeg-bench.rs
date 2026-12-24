//! Trial S7 of the plan: how long a 1920x480 frame takes to encode as JPEG with Skia and
//! with the pure Rust encoder of `ip-frame`, and how big the file is. Run it in release:
//! `cargo run -p ip-render --release -j 4 --example jpeg-bench`.

#![allow(clippy::print_stdout)]

use std::error::Error;
use std::time::{Duration, Instant};

use ip_dotnet::{DateTimeValue, DayOfWeek};
use ip_eval::{Locale, TextContext};
use ip_frame::{AlphaType, Frame, JpegEncoder, JpegSettings, PixelFormat, RustJpegEncoder};
use ip_model::{DisplayItem, GradientType, Profile, ShapeItem, TextItem};
use ip_render::{ChartClock, FrameContext, Renderer, SkiaJpegEncoder};
use ip_sensors::{History, Snapshot};

const WIDTH: i32 = 1920;
const HEIGHT: i32 = 480;
const RUNS: usize = 200;

/// Twelve panels with a gradient, each with three lines of text: what a panel shows.
fn items() -> Vec<DisplayItem> {
    let kinds = [
        GradientType::Linear,
        GradientType::Radial,
        GradientType::Sweep,
    ];
    let mut items = Vec::new();
    for at in 0..12_i32 {
        let (x, y) = (at % 6 * 320 + 10, at / 6 * 240 + 10);
        let mut shape = ShapeItem {
            width: 300,
            height: 220,
            gradient_type: kinds[at as usize % 3].clone(),
            gradient_animation_speed: 0,
            gradient_color: "#FF103050".to_owned(),
            gradient_color2: "#FF401030".to_owned(),
            fill_color: "#FF101418".to_owned(),
            frame_color: "#FF8090A0".to_owned(),
            frame_thickness: 2,
            ..ShapeItem::default()
        };
        (shape.base.x, shape.base.y) = (x, y);
        items.push(DisplayItem::Shape(shape));
        for (line, size) in [(0, 20), (1, 56), (2, 16)] {
            let mut text = TextItem::default();
            (text.base.x, text.base.y) = (x + 16, y + 16 + line * 70);
            text.base.name = format!("CPU Package {at} 45.{line} °C");
            text.style.font = "Liberation Sans".to_owned();
            text.style.font_size = size;
            text.style.color = "#FFE0E0E0".to_owned();
            items.push(DisplayItem::Text(text));
        }
    }
    items
}

fn drawn() -> Result<Frame, Box<dyn Error>> {
    let profile = Profile {
        width: WIDTH,
        height: HEIGHT,
        background_color: "#FF000000".to_owned(),
        ..Profile::default()
    };
    let (snapshot, locale) = (Snapshot::default(), Locale::INVARIANT);
    let history = History::new(Duration::MAX);
    let context = FrameContext {
        text: TextContext {
            snapshot: &snapshot,
            locale: &locale,
            // No item shows the time.
            now: DateTimeValue {
                year: 2026,
                month: 1,
                day: 1,
                hour: 0,
                minute: 0,
                second: 0,
                ticks: 0,
                day_of_week: DayOfWeek::Thursday,
                offset_minutes: 0,
            },
        },
        utc_millis: 0,
        scale: 1.0,
        charts: ChartClock {
            history: &history,
            now: Duration::ZERO,
            frame_rate: 15,
            preview: true,
        },
    };
    Ok(Renderer::new().render(&profile, &items(), &context)?.frame)
}

/// Noise over a ramp, the hardest a picture or a video gets.
fn noisy() -> Result<Frame, Box<dyn Error>> {
    let mut seed = 0x2545_f491_u32;
    let mut data = Vec::new();
    for at in 0..WIDTH * HEIGHT {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let ramp = (at % WIDTH / 8) as u8;
        let noise = (seed % 64) as u8;
        data.extend_from_slice(&[ramp, ramp.wrapping_add(noise), noise * 3, 255]);
    }
    let (format, alpha) = (PixelFormat::Bgra8888, AlphaType::Premultiplied);
    let (width, height) = (WIDTH as u32, HEIGHT as u32);
    Ok(Frame::new(width, height, format, alpha, data)?)
}

/// Median and worst tenth of the times, in milliseconds, and the size of the file.
fn measure(
    encoder: &dyn JpegEncoder,
    frame: &Frame,
    quality: u8,
) -> Result<(f64, f64, usize), Box<dyn Error>> {
    let mut times = Vec::with_capacity(RUNS);
    let mut size = 0;
    for _ in 0..RUNS {
        let started = Instant::now();
        size = encoder.encode(frame, JpegSettings::new(quality))?.len();
        times.push(started.elapsed().as_secs_f64() * 1000.0);
    }
    times.sort_by(f64::total_cmp);
    Ok((times[RUNS / 2], times[RUNS * 9 / 10], size))
}

fn main() -> Result<(), Box<dyn Error>> {
    let frames = [("drawn panel", drawn()?), ("noise", noisy()?)];
    let encoders: [(&str, &dyn JpegEncoder); 2] = [
        ("Skia", &SkiaJpegEncoder),
        ("jpeg-encoder", &RustJpegEncoder),
    ];
    println!("1920x480, 4:2:0, {RUNS} runs: median ms, 90th percentile ms, bytes");
    for (content, frame) in &frames {
        for quality in [80, 90, 95] {
            for (name, encoder) in encoders {
                let (median, slow, size) = measure(encoder, frame, quality)?;
                println!("{content:12} q{quality} {name:13} {median:7.2} {slow:7.2} {size:8}");
            }
        }
    }
    Ok(())
}
