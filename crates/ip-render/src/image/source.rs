//! Where the pictures come from besides the disk: the network and the plugins, both
//! outside this crate, and the rules that tell what a path is.

use ip_video::{VideoLocation, classify};

/// The `User-Agent` the C# sends when it downloads an image.
pub const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/58.0.3029.110 Safari/537.3";

/// Why a picture whose name leads out of the assets of its profile is not loaded.
pub(crate) const NOT_PLAIN: &str = "the image name is not a plain file name";
/// Why a path to another computer or to a device is not opened.
pub(crate) const NOT_LOCAL: &str = "network and device paths are not opened; use a drive letter";

/// Why an element of the web that names something else loads nothing.
pub(crate) const NOT_WEB: &str = "only http and https addresses are downloaded";
/// Why an element of a stream that names something else opens nothing.
pub(crate) const NOT_STREAM: &str = "only rtsp, rtsps, http and https addresses are opened";

/// The download of web images, called from threads of its own.
pub trait Network: Send + Sync {
    /// The body of `url`, asked with [`USER_AGENT`]. Anything but a successful and
    /// complete answer is an error. The implementation bounds its size and its time.
    fn get(&self, url: &str) -> Result<Vec<u8>, String>;
}

/// What a plugin has for an image of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluginFrame {
    /// No plugin publishes it: the element shows its placeholder.
    Unknown,
    /// Published, with nothing to show at the moment.
    Nothing {
        /// Width the plugin declares.
        width: u32,
        /// Height the plugin declares.
        height: u32,
    },
    /// A picture was copied into the buffer.
    Picture {
        /// Its width.
        width: u32,
        /// Its height.
        height: u32,
    },
}

/// The images the plugins draw in shared memory, asked for at every frame that shows
/// them. Nothing is kept here, so a host that stops leaves nothing to empty.
pub trait PluginImageSource {
    /// Copies the latest picture of `plugin`'s `image` into `pixels`, as premultiplied
    /// RGBA rows without padding. A source that fails one copy should give the previous
    /// picture again rather than nothing.
    fn frame(&self, plugin: &str, image: &str, pixels: &mut Vec<u8>) -> PluginFrame;
}

/// What an image element shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Origin {
    /// Nothing is named.
    Nothing,
    /// A file or a web address, which is also its key in the cache.
    Path(String),
    /// A file of the assets of the profile: a plain name in a folder the program chose,
    /// wherever that folder is. Its path is also its key.
    Asset(String),
    /// An image of a plugin.
    Plugin { plugin: String, image: String },
    /// A name or path that is not opened, and why.
    Refused {
        source: String,
        reason: &'static str,
    },
}

/// `IsUrl`: an absolute `http` or `https` address.
pub(crate) fn is_url(path: &str) -> bool {
    let path = path.trim();
    ["http://", "https://"].iter().any(|scheme| {
        let head = path.get(..scheme.len());
        head.is_some_and(|head| head.eq_ignore_ascii_case(scheme)) && path.len() > scheme.len()
    })
}

/// An address of a video stream.
pub(crate) fn is_stream(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.starts_with("rtsp://") || lower.starts_with("rtsps://")
}

/// What `LockedImage` hands to the video player, a stream or a video file, and where
/// it is.
pub(crate) fn video_location(path: &str) -> Option<VideoLocation> {
    classify(path).or_else(|| is_stream(path).then_some(VideoLocation::Network))
}

#[cfg(test)]
mod tests {
    use ip_video::VideoLocation::{File, Network};

    use super::{is_url, video_location};

    #[test]
    fn addresses_and_videos_are_told_apart_deduced() {
        assert!(is_url(" HTTPS://a/b.png"));
        assert!(!is_url("http://"));
        assert!(!is_url("C:\\pictures\\a.png"));
        assert!(!is_url("plugin-image://a/b"));
        assert_eq!(video_location("RTSP://door/live"), Some(Network));
        assert_eq!(video_location("rtsp://"), Some(Network));
        assert_eq!(video_location("http://a/b.M3U8?token=1"), Some(Network));
        assert_eq!(video_location("C:\\pictures\\a.MP4"), Some(File));
        assert_eq!(video_location("http://a/b.png?name=c.mp4"), None);
    }
}
