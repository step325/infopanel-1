//! Why a picture or a video an item names is not opened: the rules of the renderer
//! (`ip-render`, `image/found.rs`), so that the interface says it beside the item.

use ip_model::{ImageProperties, ImageType};
use ip_paths::{is_plain_name, is_remote_or_device};
use ip_plugins::plugin_image_uri;

use crate::text::media as text;

/// Why the program does not open what an item names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// A path of another computer or of a device.
    Remote,
    /// A file among the assets that is not a plain name.
    NotPlain,
    /// A web image whose address is not one of the web.
    NotWeb,
}

impl Refusal {
    pub(crate) fn reason(self) -> &'static str {
        match self {
            Self::Remote => text::REFUSED_REMOTE,
            Self::NotPlain => text::REFUSED_NOT_PLAIN,
            Self::NotWeb => text::REFUSED_NOT_WEB,
        }
    }
}

/// Whether `text` starts with `first`, whatever its case, or with `second` exactly: the
/// test of the setters of `HttpUrl` and `RtspUrl`.
pub(crate) fn has_scheme(text: &str, [first, second]: [&str; 2]) -> bool {
    let start = text.get(..first.len());
    start.is_some_and(|start| start.eq_ignore_ascii_case(first)) || text.starts_with(second)
}

pub(crate) const WEB: [&str; 2] = ["http://", "https://"];
pub(crate) const STREAM: [&str; 2] = ["rtsp://", "rtsps://"];

fn is_address(text: &str) -> bool {
    has_scheme(text, WEB) || has_scheme(text, STREAM)
}

/// A text typed where an address is expected. A web address that ends in the name of a
/// device is still an address.
pub(crate) fn address(typed: &str) -> Option<Refusal> {
    (!is_address(typed) && is_remote_or_device(typed)).then_some(Refusal::Remote)
}

/// A file the user chose, before anything of it is read.
pub(crate) fn chosen(path: &str) -> Option<Refusal> {
    is_remote_or_device(path).then_some(Refusal::Remote)
}

/// What the item names now, as the renderer will judge it.
pub(crate) fn image(image: &ImageProperties) -> Option<Refusal> {
    let written = match image.image_type {
        ImageType::Rtsp => &image.rtsp_url,
        ImageType::Url => &image.http_url,
        _ => &image.file_path,
    };
    let written = written.as_deref()?;
    if written.is_empty() || written == "NO_IMAGE" {
        return None;
    }
    let web = matches!(image.image_type, ImageType::Url | ImageType::Rtsp);
    if image.image_type == ImageType::Url && !has_scheme(written, WEB) {
        return Some(Refusal::NotWeb);
    }
    if !web && image.relative_path {
        return (!is_plain_name(written)).then_some(Refusal::NotPlain);
    }
    address(written)
}

/// The address a sensor gives an HTTP image, judged as the renderer takes it: the picture
/// of a plugin, or an address of the web, whatever the case of its scheme.
pub(crate) fn from_sensor(address: &str) -> Option<Refusal> {
    let lower = address.trim().to_ascii_lowercase();
    if plugin_image_uri(address).is_some() || has_scheme(&lower, WEB) {
        return None;
    }
    (!address.is_empty()).then_some(Refusal::NotWeb)
}
