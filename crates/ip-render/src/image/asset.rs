//! A loaded picture: which of the decoders of `LockedImage` took it.

use std::time::Duration;

use super::animation::Animation;
use super::svg::Drawing;

/// What the C# looks at to take a file for an SVG.
const HEAD: usize = 512;

/// The content of a cache entry.
pub(crate) enum Asset {
    /// Anything the codecs of Skia read, still or animated.
    Raster(Box<Animation>),
    Svg(Box<Drawing>),
    /// The load failed, and the entry says so instead of being tried again.
    Failed,
}

/// `IsSvgContent`: the file is at least 512 bytes long and its first 512 name an SVG.
fn is_svg(bytes: &[u8]) -> bool {
    let Some(head) = bytes.get(..HEAD) else {
        return false;
    };
    let head = head.to_ascii_lowercase();
    let holds = |mark: &[u8]| head.windows(mark.len()).any(|window| window == mark);
    holds(b"<svg") || holds(b"<?xml") && holds(b"svg")
}

impl Asset {
    pub(crate) fn decode(bytes: &[u8], now: Duration) -> Result<Self, String> {
        if is_svg(bytes) {
            return Drawing::load(bytes).map(|drawing| Self::Svg(Box::new(drawing)));
        }
        Animation::new(bytes, now).map(|animation| Self::Raster(Box::new(animation)))
    }

    /// The size an element without one of its own takes.
    pub(crate) fn size(&self) -> (i32, i32) {
        match self {
            Self::Raster(animation) => animation.size(),
            Self::Svg(drawing) => drawing.size(),
            Self::Failed => (0, 0),
        }
    }

    /// Whether it draws: a download cut short opens and then fails to decode.
    pub(crate) fn is_whole(&mut self) -> bool {
        match self {
            Self::Raster(animation) => animation.decodes(),
            Self::Svg(_) => true,
            Self::Failed => false,
        }
    }

    /// Drops the resized frames nobody has drawn for a while.
    pub(crate) fn sweep(&mut self, now: Duration) {
        if let Self::Raster(animation) = self {
            animation.sweep(now);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::is_svg;

    #[test]
    fn an_svg_needs_512_bytes_and_a_mark_among_them_deduced() {
        let padded = |head: &str| format!("{head}{}", " ".repeat(512)).into_bytes();
        assert!(is_svg(&padded("<SVG>")));
        assert!(is_svg(&padded("<?xml?><!-- Svg -->")));
        assert!(!is_svg(&padded("<?xml?><html/>")));
        assert!(!is_svg(b"<svg/>"));
        assert!(!is_svg(&padded(&format!("{}<svg>", " ".repeat(512)))));
    }
}
