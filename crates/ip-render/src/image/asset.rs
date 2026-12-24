//! A loaded picture: which of the decoders of `LockedImage` took it.

use std::sync::Arc;
use std::time::Duration;

use ip_svg::{Reader, Request};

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
    /// An SVG the helper has measured, with its file for the drawings to come.
    Svg {
        bytes: Arc<[u8]>,
        natural: (i32, i32),
    },
}

impl Prepared {
    /// Asks the helper the size of the SVG `source` gives, once it has a place for it.
    /// No pixels are asked: at its natural size a picture may take far more than at the
    /// sizes it is shown at. It may take long: not for the drawing thread.
    pub(crate) fn measured<B: AsRef<[u8]> + Into<Arc<[u8]>>>(
        source: impl FnOnce() -> Result<B, String>,
        svg: Option<&Reader>,
    ) -> Result<Self, String> {
        let svg = svg.ok_or(NO_READER)?;
        let (bytes, picture) = svg.draw_from(source, Request::Measure)?;
        Ok(Self::Svg {
            bytes: bytes.into(),
            natural: picture.natural,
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
            Prepared::Svg { bytes, natural } => {
                Ok(Self::Svg(Box::new(Vector::new(bytes, natural))))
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
    pub(crate) fn sweep(&mut self, now: Duration, persistent: bool) {
        match self {
            Self::Raster(animation) => animation.sweep(now),
            Self::Svg(vector) => vector.sweep(now, persistent),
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
