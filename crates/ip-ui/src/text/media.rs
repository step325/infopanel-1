//! The panels of the pictures and of the gauge.

pub(crate) const PATH: &str = "Path";
pub(crate) const SELECT_MEDIA: &str = "Select Media";
pub(crate) const RTSP_URL: &str = "RTSP Stream URL";
pub(crate) const HTTP_URL: &str = "HTTP/HTTPS URL";
pub(crate) const TAB_TO_APPLY: &str = "Tab to apply.";
pub(crate) const REFRESH: &str = "Refresh every (s), 0 = never";
pub(crate) const REFRESH_HINT: &str = "Re-downloads the image periodically for webcams, \
    rendered dashboards and other changing sources.";
pub(crate) const WIDTH: &str = "Width";
pub(crate) const HEIGHT: &str = "Height";
pub(crate) const SCALE: &str = "Resize scale";
pub(crate) const VOLUME: &str = "Volume";
pub(crate) const LAYER: &str = "Add Fill Layer";
pub(crate) const LAYER_COLOR: &str = "Fill color";
pub(crate) const NAME: &str = "Name";
pub(crate) const TYPE: &str = "Type";
pub(crate) const CACHE: &str = "Use Caching";
pub(crate) const SHOW_PANEL: &str = "Show Panel";
pub(crate) const SHOW_FROM: &str = "Show when ≥ Threshold #1";
pub(crate) const HIDE_ABOVE: &str = "Hide when > Threshold #2";

pub(crate) const MIN_VALUE: &str = "Min value (sensor lower bound)";
pub(crate) const MAX_VALUE: &str = "Max value (sensor upper bound)";
pub(crate) const ANIMATION_SPEED: &str = "Animation speed (index-units/sec)";
pub(crate) const ANIMATION_HINT: &str = "0 = instant; higher = smoother, slower follow";
pub(crate) const MIRROR: &str = "Mirror";
pub(crate) const IMAGES_HINT: &str = "Select up to 101 images for display.";
pub(crate) const STEP: &str = "Step";
pub(crate) const SELECT_IMAGES: &str = "Select Images";
pub(crate) const MOVE_IMAGE_UP: &str = "Move Image Up";
pub(crate) const MOVE_IMAGE_DOWN: &str = "Move Image Down";
pub(crate) const DELETE_IMAGES: &str = "Delete Images";
pub(crate) const NOT_AN_IMAGE: &str = "(kept as it is)";
pub(crate) const TOO_MANY_TITLE: &str = "File Selection Error";
pub(crate) const TOO_MANY: &str = "You can only select a maximum of 101 images.";

pub(crate) const REFUSED_TITLE: &str = "Path refused";
pub(crate) const REFUSED_REMOTE: &str = "Path refused: network and device paths are not \
    opened.";
pub(crate) const REFUSED_NOT_PLAIN: &str = "Path refused: a file of the profile is named \
    with a path that is not a plain file name.";
pub(crate) const REFUSED_NOT_WEB: &str = "Path refused: the address of a web image is \
    not a web address.";
pub(crate) const COPY_FAILED: &str = "File not added";

/// A file whose extension is not one of those asked for.
pub(crate) fn unsupported(name: &str) -> String {
    format!("{name} is not one of the supported types.")
}

pub(crate) const IMAGE_PREVIEW: &str = "Image preview";
pub(crate) const GAUGE_PREVIEW: &str = "Gauge preview";

pub(crate) fn picture_of(file: &str) -> String {
    format!("Picture {file}")
}
