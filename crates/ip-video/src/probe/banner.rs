//! The description `ffmpeg -i` writes on its error output.

use crate::{Rate, Size, VideoInfo};

/// What the description says.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Banner {
    /// The first video stream.
    Video(VideoInfo),
    /// An input with no video in it.
    NoVideo,
    /// No input at all: an error.
    Unreadable,
}

/// The comma-separated parts of a stream line; commas in brackets do not separate.
fn parts(line: &str) -> Vec<&str> {
    let mut depth = 0i32;
    line.split(|c: char| {
        depth += match c {
            '(' | '[' => 1,
            ')' | ']' => -1,
            _ => 0,
        };
        c == ',' && depth == 0
    })
    .map(str::trim)
    .collect()
}

/// `64x48 [SAR 1:1 DAR 4:3]` as a size.
fn size_of(part: &str) -> Option<Size> {
    let (width, height) = part.split_whitespace().next()?.split_once('x')?;
    let side = |text: &str| text.parse().ok().filter(|&side: &u32| side > 0);
    Some(Size::new(side(width)?, side(height)?))
}

/// `29.97 fps`: FFmpeg rounds the NTSC rates to two decimals.
fn rate_of(part: &str, unit: &str) -> Option<Rate> {
    let value: f64 = part.strip_suffix(unit)?.trim().parse().ok()?;
    let thousands = (value * 1.001).round();
    let ntsc = value.fract() != 0.0 && (value * 1.001 - thousands).abs() < 0.01;
    match ntsc {
        true => Rate::new((thousands * 1000.0) as u32, 1001),
        false => Rate::new((value * 100.0).round() as u32, 100).map(reduced),
    }
}

/// `1000/100` as `10/1`.
fn reduced(rate: Rate) -> Rate {
    let whole = rate.per_second();
    let simple = (whole.fract() == 0.0)
        .then(|| Rate::new(whole as u32, 1))
        .flatten();
    simple.unwrap_or(rate)
}

/// `00:00:02.02` in seconds.
fn seconds(clock: &str) -> Option<f64> {
    clock.split(':').try_fold(0.0, |total, part| {
        Some(total * 60.0 + part.parse::<f64>().ok()?)
    })
}

fn rotation(line: &str) -> Option<f64> {
    let (_, rest) = line.split_once("rotation of ")?;
    rest.split_whitespace().next()?.parse().ok()
}

fn stream(line: &str) -> Option<(Size, Option<Rate>)> {
    let line = line.trim();
    let shown = line.starts_with("Stream #") && !line.contains("(attached pic)");
    let (_, description) = line.split_once(": Video: ").filter(|_| shown)?;
    let parts = parts(description);
    let size = parts.iter().copied().find_map(size_of)?;
    let find = |unit| parts.iter().find_map(|part| rate_of(part, unit));
    Some((size, find(" fps").or_else(|| find(" tbr"))))
}

/// Reads the description of one input.
pub(super) fn parse(text: &str) -> Banner {
    let mut lines = text.lines();
    let Some((size, rate)) = lines.by_ref().find_map(stream) else {
        let described = text.lines().any(|line| line.starts_with("Input #"));
        return match described {
            true => Banner::NoVideo,
            false => Banner::Unreadable,
        };
    };
    // The rotation is printed under its stream, before the next one.
    let turned = lines
        .take_while(|line| !line.trim().starts_with("Stream #"))
        .find_map(rotation);
    let duration = text.lines().find_map(|line| {
        let rest = line.trim().strip_prefix("Duration: ")?;
        seconds(rest.split(',').next()?)
    });
    Banner::Video(VideoInfo::new(size, turned, rate, duration))
}

#[cfg(test)]
#[path = "banner_tests.rs"]
mod tests;
