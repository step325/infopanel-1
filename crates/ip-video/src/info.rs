//! What is read from a video before playing it.

use std::fmt;
use std::time::Duration;

use crate::VideoError;

/// Highest frame rate believed; above it the header is giving a time base, not a rate.
const MAX_RATE: f64 = 240.0;
/// Longest side of a frame.
const MAX_SIDE: u32 = 8192;
/// Largest frame, an 8K one: about 132 MB.
const MAX_PIXELS: u64 = 7680 * 4320;

/// A size in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    /// Width.
    pub width: u32,
    /// Height.
    pub height: u32,
}

impl Size {
    /// Width by height.
    pub const fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    /// Bytes of a BGRA frame of this size, or why it cannot be made.
    pub(crate) fn frame_bytes(self) -> Result<usize, VideoError> {
        let Self { width, height } = self;
        let pixels = u64::from(width) * u64::from(height);
        let possible = width <= MAX_SIDE && height <= MAX_SIDE;
        usize::try_from(pixels * 4)
            .ok()
            .filter(|_| possible && pixels > 0 && pixels <= MAX_PIXELS)
            .ok_or(VideoError::Size { width, height })
    }
}

/// Frames per second, as a fraction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rate {
    num: u32,
    den: u32,
}

impl Rate {
    /// Used when the video does not say.
    pub const DEFAULT: Self = Self { num: 30, den: 1 };

    /// `num / den` frames per second, if above zero and believable.
    pub fn new(num: u32, den: u32) -> Option<Self> {
        let rate = f64::from(num) / f64::from(den);
        (num > 0 && den > 0 && rate <= MAX_RATE).then_some(Self { num, den })
    }

    /// Frames per second.
    pub fn per_second(self) -> f64 {
        f64::from(self.num) / f64::from(self.den)
    }

    /// Time from one frame to the next.
    pub fn interval(self) -> Duration {
        self.time_of(1)
    }

    /// Time of the given frame, counting from zero.
    pub fn time_of(self, frame: u64) -> Duration {
        let nanos = u128::from(frame) * u128::from(self.den) * 1_000_000_000 / u128::from(self.num);
        Duration::from_nanos(u64::try_from(nanos).unwrap_or(u64::MAX))
    }

    /// Frames shown in the given time, to the nearest one.
    pub fn frames_in(self, time: Duration) -> u64 {
        (time.as_secs_f64() * self.per_second()).round() as u64
    }
}

impl fmt::Display for Rate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.num, self.den)
    }
}

/// A video as it is shown: a quarter turn written in the file is already applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VideoInfo {
    /// Size of the picture.
    pub size: Size,
    /// Frames per second.
    pub frame_rate: Rate,
    /// Length, if the file says it.
    pub duration: Option<Duration>,
}

impl VideoInfo {
    /// From the values as stored: `degrees` of rotation and `seconds` of length.
    pub(crate) fn new(
        stored: Size,
        degrees: Option<f64>,
        frame_rate: Option<Rate>,
        seconds: Option<f64>,
    ) -> Self {
        let turned = degrees.is_some_and(|d| (d.abs().round() as u64) % 180 == 90);
        let size = match turned {
            true => Size::new(stored.height, stored.width),
            false => stored,
        };
        let duration = seconds
            .and_then(|s| Duration::try_from_secs_f64(s).ok())
            .filter(|d| !d.is_zero());
        let frame_rate = frame_rate.unwrap_or(Rate::DEFAULT);
        Self {
            size,
            frame_rate,
            duration,
        }
    }
}
