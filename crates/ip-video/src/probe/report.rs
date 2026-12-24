//! The sections `ffprobe -of default` prints.

use super::banner;
use crate::info::{Header, KEPT_MATRICES};
use crate::{Rate, Size, VideoInfo};

#[derive(Default)]
struct Fields<'a> {
    width: Option<&'a str>,
    height: Option<&'a str>,
    average: Option<&'a str>,
    base: Option<&'a str>,
    rotation: Option<&'a str>,
    stream_duration: Option<&'a str>,
    file_duration: Option<&'a str>,
    /// The `DURATION` tag of the stream, which MKV and WebM write.
    tagged_duration: Option<&'a str>,
    matrix: Option<&'a str>,
}

impl<'a> Fields<'a> {
    fn read(text: &'a str) -> Self {
        let mut fields = Self::default();
        let mut in_format = false;
        for line in text.lines().map(str::trim) {
            match line {
                "[FORMAT]" => in_format = true,
                "[/FORMAT]" => in_format = false,
                _ => fields.take(line, in_format),
            }
        }
        fields
    }

    fn take(&mut self, line: &'a str, in_format: bool) {
        let Some((key, value)) = line.split_once('=') else {
            return;
        };
        let slot = match key {
            "width" => &mut self.width,
            "height" => &mut self.height,
            "avg_frame_rate" => &mut self.average,
            "r_frame_rate" => &mut self.base,
            "rotation" => &mut self.rotation,
            "color_space" => &mut self.matrix,
            "duration" if in_format => &mut self.file_duration,
            "duration" => &mut self.stream_duration,
            "TAG:DURATION" => &mut self.tagged_duration,
            _ => return,
        };
        *slot = Some(value);
    }
}

fn fraction(text: &str) -> Option<Rate> {
    let (num, den) = text.split_once('/')?;
    Rate::new(num.parse().ok()?, den.parse().ok()?)
}

fn number(text: Option<&str>) -> Option<f64> {
    text?.parse().ok()
}

impl Fields<'_> {
    /// `ffprobe` gives the stream of a very short MKV the length of the whole file, with
    /// its sound: a stream that long may not have a length of its own.
    fn as_long_as_the_file(&self) -> bool {
        let stream = number(self.stream_duration);
        stream.is_some() && stream == number(self.file_duration)
    }

    fn video_seconds(&self) -> Option<f64> {
        let tagged = self.tagged_duration.and_then(banner::seconds);
        let stated = number(self.stream_duration);
        match self.as_long_as_the_file() {
            true => tagged.or(stated),
            false => stated,
        }
    }
}

/// The first video stream, or `None` if there is none.
pub(super) fn parse(text: &str) -> Option<VideoInfo> {
    let fields = Fields::read(text);
    let side = |value: Option<&str>| value?.parse().ok().filter(|&side: &u32| side > 0);
    let size = Size::new(side(fields.width)?, side(fields.height)?);
    let rate = fields
        .average
        .and_then(fraction)
        .or_else(|| fields.base.and_then(fraction));
    Some(VideoInfo::new(Header {
        size,
        degrees: number(fields.rotation),
        frame_rate: rate,
        video_seconds: fields.video_seconds(),
        file_seconds: number(fields.file_duration),
        declares_matrix: fields.matrix.is_some_and(|m| KEPT_MATRICES.contains(&m)),
    }))
}

/// Whether the length of the video stream could be the one of its sound: it is the one
/// of the file and no tag says otherwise.
pub(super) fn in_doubt(text: &str) -> bool {
    let fields = Fields::read(text);
    fields.tagged_duration.is_none() && fields.as_long_as_the_file()
}

#[cfg(test)]
#[path = "report_tests.rs"]
mod tests;
