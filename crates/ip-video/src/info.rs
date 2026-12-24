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

/// The labels the player of the original reads from a file (`VideoStream` of FlyleafLib);
/// for any other, `smpte170m` included, it goes by the height. `gbr` is RGB, with no
/// matrix to choose.
pub(crate) const KEPT_MATRICES: [&str; 5] = ["gbr", "bt709", "bt470bg", "bt2020nc", "bt2020c"];

/// The matrix that turns the colors of a video into RGB, when the file declares none of
/// [`KEPT_MATRICES`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Matrix {
    Bt601,
    Bt709,
}

impl Matrix {
    /// The rule of the player of the original (`VideoStream.Refresh` of FlyleafLib).
    fn of_height(height: u32) -> Self {
        match height <= 576 {
            true => Self::Bt601,
            false => Self::Bt709,
        }
    }

    /// Its name for the `scale` filter.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Bt601 => "bt601",
            Self::Bt709 => "bt709",
        }
    }
}

/// What the header of a file says, as stored in it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Header {
    pub(crate) size: Size,
    /// Rotation to apply.
    pub(crate) degrees: Option<f64>,
    pub(crate) frame_rate: Option<Rate>,
    /// Length of the video stream.
    pub(crate) video_seconds: Option<f64>,
    /// Length of the whole file, with its sound.
    pub(crate) file_seconds: Option<f64>,
    /// Whether the file names one of [`KEPT_MATRICES`].
    pub(crate) declares_matrix: bool,
}

/// A video as it is shown: a quarter turn written in the file is already applied.
///
/// This differs from the original on purpose: it reports the size as stored, so a video
/// filmed upright by a phone has its sides swapped there and an image element with an
/// automatic size changes its proportions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VideoInfo {
    /// Size of the picture.
    pub size: Size,
    /// Frames per second.
    pub frame_rate: Rate,
    /// Length, if the file says it.
    pub duration: Option<Duration>,
    /// Length of the video alone, when the file tells it apart from the sound.
    pub(crate) video_length: Option<Duration>,
    /// What to convert the colors with, if the file names no matrix that is kept.
    pub(crate) assumed_matrix: Option<Matrix>,
}

fn length(seconds: Option<f64>) -> Option<Duration> {
    seconds
        .and_then(|s| Duration::try_from_secs_f64(s).ok())
        .filter(|d| !d.is_zero())
}

impl VideoInfo {
    pub(crate) fn new(header: Header) -> Self {
        let stored = header.size;
        let quarter = |d: f64| (d.abs().round() as u64) % 180 == 90;
        let size = match header.degrees.is_some_and(quarter) {
            true => Size::new(stored.height, stored.width),
            false => stored,
        };
        let video_length = length(header.video_seconds);
        let matrix = Matrix::of_height(stored.height);
        Self {
            size,
            frame_rate: header.frame_rate.unwrap_or(Rate::DEFAULT),
            duration: video_length.or_else(|| length(header.file_seconds)),
            video_length,
            assumed_matrix: (!header.declares_matrix).then_some(matrix),
        }
    }
}
