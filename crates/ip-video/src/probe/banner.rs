//! The description `ffmpeg -i` writes on its error output.

use crate::info::Header;
use crate::{Rate, Size, VideoInfo};

/// The names FFmpeg gives the color matrices.
const MATRICES: [&str; 16] = [
    "gbr",
    "bt709",
    "fcc",
    "bt470bg",
    "smpte170m",
    "smpte240m",
    "ycgco",
    "bt2020nc",
    "bt2020c",
    "smpte2085",
    "chroma-derived-nc",
    "chroma-derived-c",
    "ictcp",
    "ipt-c2",
    "ycgco-re",
    "ycgco-ro",
];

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

/// `yuv420p(tv, bt709/unknown/unknown, progressive)`: the matrix is the first of the
/// three names, or the only one when they agree.
fn declares_matrix(format: &str) -> bool {
    let inside = format.split_once('(').map(|(_, inside)| inside);
    inside.is_some_and(|inside| {
        inside.trim_end_matches(')').split(',').any(|item| {
            let name = item.split('/').next().unwrap_or_default().trim();
            MATRICES.contains(&name)
        })
    })
}

/// The header as far as the line of a video stream tells it.
fn stream(line: &str) -> Option<Header> {
    let line = line.trim();
    let shown = line.starts_with("Stream #") && !line.contains("(attached pic)");
    let (_, description) = line.split_once(": Video: ").filter(|_| shown)?;
    let parts = parts(description);
    let size = parts.iter().copied().find_map(size_of)?;
    let find = |unit| parts.iter().find_map(|part| rate_of(part, unit));
    Some(Header {
        size,
        degrees: None,
        frame_rate: find(" fps").or_else(|| find(" tbr")),
        video_seconds: None,
        file_seconds: None,
        declares_matrix: parts.get(1).is_some_and(|format| declares_matrix(format)),
    })
}

/// Reads the description of one input.
pub(super) fn parse(text: &str) -> Banner {
    let mut lines = text.lines();
    let Some(header) = lines.by_ref().find_map(stream) else {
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
    // The one duration printed is the file's: it says nothing of the video alone.
    Banner::Video(VideoInfo::new(Header {
        degrees: turned,
        file_seconds: duration,
        ..header
    }))
}

#[cfg(test)]
#[path = "banner_tests.rs"]
mod tests;
