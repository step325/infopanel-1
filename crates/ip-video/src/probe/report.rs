//! The sections `ffprobe -of default` prints.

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
            "duration" if in_format => &mut self.file_duration,
            "duration" => &mut self.stream_duration,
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

/// The first video stream, or `None` if there is none.
pub(super) fn parse(text: &str) -> Option<VideoInfo> {
    let fields = Fields::read(text);
    let side = |value: Option<&str>| value?.parse().ok().filter(|&side: &u32| side > 0);
    let size = Size::new(side(fields.width)?, side(fields.height)?);
    let rate = fields
        .average
        .and_then(fraction)
        .or_else(|| fields.base.and_then(fraction));
    let seconds = number(fields.stream_duration).or_else(|| number(fields.file_duration));
    Some(VideoInfo::new(size, number(fields.rotation), rate, seconds))
}

#[cfg(test)]
#[path = "report_tests.rs"]
mod tests;
