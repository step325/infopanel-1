//! A picture read by the codecs of Skia: its frames, their times and the frame of now.
//! The C# keeps one stopwatch per cached file, so every consumer shows the same frame;
//! here the entry keeps the time it started.

mod compose;
mod scaled;

use std::time::Duration;

use skia_safe::codec::Codec;
use skia_safe::{AlphaType, Data, ImageInfo};

use scaled::Scaled;

/// A frame without a duration lasts this long, in milliseconds.
const DEFAULT_DURATION: i64 = 100;
/// The stopwatch starts again after a day.
const DAY: u128 = 86_400_000;
/// The largest picture accepted, in pixels.
pub(crate) const LARGEST: i64 = 64 * 1024 * 1024;

/// A decoded file and what has been composed and resized of it.
pub(crate) struct Animation {
    codec: Codec<'static>,
    /// Of the composed frames.
    info: ImageInfo,
    /// When each frame ends, from the start of the loop; empty for a still picture.
    ends: Vec<i64>,
    started: Duration,
    /// The last frame composed that the next ones may be drawn over.
    canvas: Vec<u8>,
    held: Option<usize>,
    /// The last frame composed.
    frame: Vec<u8>,
    shown: Option<usize>,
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

impl Animation {
    pub(crate) fn new(bytes: &[u8], now: Duration) -> Result<Self, String> {
        let codec = Codec::from_data(Data::new_copy(bytes));
        let mut codec = codec.ok_or("unsupported image format")?;
        let info = codec.info();
        let pixels = i64::from(info.width()) * i64::from(info.height());
        if pixels <= 0 || pixels > LARGEST {
            return Err(format!("{}x{} pixels", info.width(), info.height()));
        }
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
            started: now,
            canvas: Vec::new(),
            held: None,
            frame: Vec::new(),
            shown: None,
            scaled: Scaled::default(),
        })
    }

    pub(crate) fn size(&self) -> (i32, i32) {
        (self.info.width(), self.info.height())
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
