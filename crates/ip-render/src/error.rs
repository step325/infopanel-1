//! Errors of the drawing.

/// Why a frame, an element or a picture could not be drawn.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RenderError {
    /// Skia cannot make a surface of this size.
    #[error("no surface of {width}x{height} pixels")]
    Surface {
        /// Requested width.
        width: i32,
        /// Requested height.
        height: i32,
    },
    /// A color that SkiaSharp would refuse.
    #[error("not a color: {0:?}")]
    Color(String),
    /// The system offers no font at all.
    #[error("no font available for {0:?}")]
    NoFont(String),
    /// The data of a font cannot be read by the shaper.
    #[error("the font {0:?} cannot be shaped")]
    Shaping(String),
    /// The kind of element this crate does not draw yet.
    #[error("elements of kind {0} are not drawn yet")]
    NotDrawnYet(&'static str),
    /// A donut narrower than two pixels has no ring; the C# throws on it.
    #[error("no ring in a donut {0} pixels wide")]
    Donut(i32),
    /// A picture cannot be decoded or encoded.
    #[error("cannot {0} the picture")]
    Picture(&'static str),
    /// A picture cannot be written to its file.
    #[error("cannot save the picture: {0}")]
    Save(String),
    /// Two pictures of different size cannot be compared.
    #[error("pictures of {expected:?} and {actual:?} pixels")]
    SizeMismatch {
        /// Width and height of the reference.
        expected: (u32, u32),
        /// Width and height of the other.
        actual: (u32, u32),
    },
    /// The pixels do not make a frame.
    #[error(transparent)]
    Frame(#[from] ip_frame::FrameError),
}
