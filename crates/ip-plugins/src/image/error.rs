//! Why an image gives no frame.

use std::io;

/// A failure to open or to read one plugin image. None is final: a later resize or load
/// replaces the memory.
#[derive(Debug, thiserror::Error)]
pub enum ImageError {
    /// No loaded plugin has this image.
    #[error("no plugin image of this name")]
    NoSuchImage,
    /// The memory of the last load or resize could not be opened.
    #[error("the shared memory of the image is not open")]
    NotOpen,
    /// The shared memory could not be opened.
    #[error("cannot open the shared memory: {0}")]
    Open(#[from] io::Error),
    /// The host declares an image that cannot be.
    #[error("impossible image of {width}x{height} in {buffer_size} bytes")]
    Descriptor {
        /// Declared width.
        width: i32,
        /// Declared height.
        height: i32,
        /// Declared size of the whole memory.
        buffer_size: i64,
    },
    /// The memory is smaller than the image needs.
    #[error("the shared memory is smaller than its image")]
    ShortMemory,
    /// The header says that there is no image.
    #[error("the image is empty")]
    Empty,
    /// The header and the descriptor disagree on the size.
    #[error("the shared memory holds {width}x{height}, not what was declared")]
    HeaderMismatch {
        /// Width in the header.
        width: u32,
        /// Height in the header.
        height: u32,
    },
    /// The active buffer is neither 0 nor 1.
    #[error("active buffer {0} is neither 0 nor 1")]
    BadIndex(u32),
    /// The plugin published a new frame during every copy.
    #[error("the image changed during every copy")]
    Torn,
}
