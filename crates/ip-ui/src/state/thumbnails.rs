//! The pictures of the property panels, which the program renders like the previews of
//! the profiles (`MyImage`).

use ip_model::Guid;

use super::AppState;

/// Where a picture of a panel comes from.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PictureSource {
    /// A file among the assets of the profile.
    Asset(String),
    /// A file elsewhere, as written.
    File(String),
    /// An address: of a picture or a video on the web, of a stream, or of the picture of
    /// a plugin (`plugin-image://plugin/image`).
    Address(String),
}

/// One picture asked of the program: what `source` shows, without the layer, scale or
/// rotation of its item, fitted within `size` keeping its shape. A video or an animation
/// is followed by replacing its frame.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Thumbnail {
    /// The profile, whose assets an [`PictureSource::Asset`] is among.
    pub profile: Guid,
    /// What to show.
    pub source: PictureSource,
    /// The box, in points.
    pub size: [u32; 2],
}

impl AppState {
    /// The pictures on the screen: the program renders each into
    /// [`AppState::thumbnails`]. What a source names has passed the rules of the
    /// renderer. Empty away from a panel that shows pictures.
    pub fn wanted_thumbnails(&self) -> &[Thumbnail] {
        &self.wanted_thumbnails
    }

    pub(crate) fn want_thumbnail(&mut self, thumbnail: Thumbnail) {
        if !self.wanted_thumbnails.contains(&thumbnail) {
            self.wanted_thumbnails.push(thumbnail);
        }
    }

    /// Nothing is on the screen.
    pub(crate) fn want_no_picture(&mut self) {
        self.wanted_previews.clear();
        self.wanted_canvas = None;
        self.wanted_thumbnails.clear();
    }
}
