//! A picture read by the codecs of Skia: its frames, their times and the frame of now.
//! The C# keeps one stopwatch per cached file, so every consumer shows the same frame;
//! here the entry keeps the time it started.

mod compose;
mod scaled;

use std::collections::HashSet;
use std::time::Duration;

use skia_safe::codec::Codec;
use skia_safe::{AlphaType, Data, ImageInfo};

use scaled::Scaled;

/// A frame without a duration lasts this long, in milliseconds.
const DEFAULT_DURATION: i64 = 100;
/// The stopwatch starts again after a day.
const DAY: u128 = 86_400_000;
/// The most pixels of a picture held decoded.
pub(crate) const LARGEST: i64 = 64 * 1024 * 1024;

/// A decoded file and what has been composed and resized of it.
pub(crate) struct Animation {
    codec: Codec<'static>,
    /// Of the composed frames.
    info: ImageInfo,
    /// Width and height of the file, larger than those of `info` when it was reduced.
    natural: (i32, i32),
    /// The most pixels held.
    limit: i64,
    /// When each frame ends, from the start of the loop; empty for a still picture.
    ends: Vec<i64>,
    started: Duration,
    /// The last frame composed that the next ones may be drawn over.
    canvas: Vec<u8>,
    held: Option<usize>,
    /// The last frame composed.
    frame: Vec<u8>,
    shown: Option<usize>,
    /// Frames that failed to decode, not to be tried again at every frame drawn.
    bad: HashSet<usize>,
    scaled: Scaled,
}

fn ends(codec: &mut Codec<'static>, frames: usize) -> Vec<i64> {
    if frames < 2 {
        return Vec::new();
    }
    let mut total = 0;
    (0..frames)
        .map(|index| {
            let duration = codec.get_frame_info(index).map_or(0, |info| info.duration);
            total += match duration {
                1.. => i64::from(duration),
                _ => DEFAULT_DURATION,
            };
            total
        })
        .collect()
}

fn pixels(width: i32, height: i32) -> i64 {
    i64::from(width) * i64::from(height)
}

/// What a file of `info` is decoded to so that it holds `limit` pixels at most: as it
/// is, or for a still picture a fraction of it, which JPEG can do.
fn decoded(codec: &mut Codec<'static>, info: ImageInfo, limit: i64) -> Result<ImageInfo, String> {
    let (width, height) = (info.width(), info.height());
    let held = |width, height| (1..=limit).contains(&pixels(width, height));
    if held(width, height) {
        return Ok(info);
    }
    let still = codec.get_frame_count() <= 1;
    let reduced = [0.5, 0.25, 0.125].into_iter().filter(|_| still);
    let reduced = reduced.map(|scale| codec.get_scaled_dimensions(scale));
    let mut fitting = reduced.filter(|size| held(size.width, size.height));
    let size = fitting.next();
    let size = size.ok_or_else(|| format!("{width}x{height} pixels"))?;
    Ok(info.with_dimensions(size))
}

impl Animation {
    pub(crate) fn new(bytes: &[u8], now: Duration) -> Result<Self, String> {
        Self::within(bytes, now, LARGEST)
    }

    /// As [`new`](Animation::new), holding `limit` pixels at most.
    pub(crate) fn within(bytes: &[u8], now: Duration, limit: i64) -> Result<Self, String> {
        let codec = Codec::from_data(Data::new_copy(bytes));
        let mut codec = codec.ok_or("unsupported image format")?;
        let info = codec.info();
        let natural = (info.width(), info.height());
        let info = decoded(&mut codec, info, limit)?;
        let frames = codec.get_frame_count().max(1);
        // A picture that starts opaque may clear parts of itself later, which the codec
        // refuses into opaque pixels.
        let info = match info.alpha_type() {
            AlphaType::Opaque if frames > 1 => info.with_alpha_type(AlphaType::Unpremul),
            _ => info,
        };
        Ok(Self {
            ends: ends(&mut codec, frames),
            codec,
            info,
            natural,
            limit,
            started: now,
            canvas: Vec::new(),
            held: None,
            frame: Vec::new(),
            shown: None,
            bad: HashSet::new(),
            scaled: Scaled::default(),
        })
    }

    pub(crate) fn size(&self) -> (i32, i32) {
        self.natural
    }

    pub(crate) fn frames(&self) -> usize {
        self.ends.len().max(1)
    }

    /// Length of the loop in milliseconds, 0 for a still picture.
    pub(crate) fn total(&self) -> i64 {
        self.ends.last().copied().unwrap_or(0)
    }

    /// `GetCurrentFrameCount`. At the very end of a frame it is still that frame, and
    /// the loop count of the file is ignored.
    pub(crate) fn frame_at(&mut self, now: Duration) -> usize {
        let total = self.total();
        if total == 0 {
            return 0;
        }
        let mut elapsed = now.saturating_sub(self.started).as_millis();
        if elapsed >= DAY {
            self.started = now;
            elapsed = 0;
        }
        let time = (elapsed % total.unsigned_abs() as u128) as i64;
        let index = self.ends.partition_point(|&end| end < time);
        if index < self.ends.len() { index } else { 0 }
    }
}

#[cfg(test)]
mod tests;
