//! A loaded picture: which of the decoders of `LockedImage` took it.

use std::sync::Arc;
use std::time::Duration;

use ip_svg::{Picture, Reader, Request};

use super::animation::Animation;
use super::vector::Vector;

/// What the C# looks at to take a file for an SVG.
pub(crate) const HEAD: usize = 512;

/// Why an SVG is not drawn when the program has set no helper.
pub(crate) const NO_READER: &str = "no SVG reader is set";

/// What the loader thread hands to the drawing thread.
pub(crate) enum Prepared {
    /// For the codecs of Skia.
    Raster(Vec<u8>),
    /// An SVG the helper has drawn, with its file for the sizes to come.
    Svg { bytes: Arc<[u8]>, picture: Picture },
}

impl Prepared {
    /// Drawing an SVG may take long: not for the drawing thread.
    pub(crate) fn new(bytes: Vec<u8>, svg: Option<&Reader>) -> Result<Self, String> {
        if !is_svg(&bytes) {
            return Ok(Self::Raster(bytes));
        }
        let svg = svg.ok_or(NO_READER)?;
        let picture = svg.draw(&bytes, Request::Natural)?;
        Ok(Self::Svg {
            bytes: bytes.into(),
            picture,
        })
    }
}

/// The content of a cache entry.
pub(crate) enum Asset {
    /// Anything the codecs of Skia read, still or animated.
    Raster(Box<Animation>),
    Svg(Box<Vector>),
    /// The load failed, and the entry says so instead of being tried again.
    Failed,
}

/// `IsSvgContent`: the file is at least 512 bytes long and its first 512 name an SVG.
pub(crate) fn is_svg(bytes: &[u8]) -> bool {
    let Some(head) = bytes.get(..HEAD) else {
        return false;
    };
    let head = head.to_ascii_lowercase();
    let holds = |mark: &[u8]| head.windows(mark.len()).any(|window| window == mark);
    holds(b"<svg") || holds(b"<?xml") && holds(b"svg")
}

impl Asset {
    pub(crate) fn decode(prepared: Prepared, now: Duration) -> Result<Self, String> {
        match prepared {
            Prepared::Svg { bytes, picture } => {
                let vector = Vector::new(bytes, &picture);
                vector.map(|vector| Self::Svg(Box::new(vector)))
            }
            Prepared::Raster(bytes) => {
                let animation = Animation::new(&bytes, now);
                animation.map(|animation| Self::Raster(Box::new(animation)))
            }
        }
    }

    /// The size an element without one of its own takes.
    pub(crate) fn size(&self) -> (i32, i32) {
        match self {
            Self::Raster(animation) => animation.size(),
            Self::Svg(vector) => vector.size(),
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

    /// Drops the resized frames and sizes nobody has drawn for a while.
    pub(crate) fn sweep(&mut self, now: Duration) {
        match self {
            Self::Raster(animation) => animation.sweep(now),
            Self::Svg(vector) => vector.sweep(now),
            Self::Failed => {}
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
