//! The picture an image element or a gauge shows: where it is, and how it is drawn.

use ip_model::{ImageProperties, ImageType};
use ip_paths::{is_plain_name, is_remote_or_device};
use ip_video::VideoLocation;
use skia_safe::Image;

use super::asset::Asset;
use super::draw::{self, Placement};
use super::plugin;
use super::source::{
    NOT_LOCAL, NOT_PLAIN, NOT_STREAM, NOT_WEB, Origin, is_stream, is_url, video_location,
};
use super::store::{Drawing, Wanted};
use super::video::{NOT_PLAYED, Shot, bar::Bar};
use crate::RenderError;
use crate::scene::Painter;

/// A picture ready to be drawn.
pub(crate) enum Found {
    /// In the cache, under this key.
    Stored {
        key: String,
        size: (i32, i32),
    },
    Plugin {
        size: (i32, i32),
        picture: Option<Image>,
    },
    Video(Shot),
}

impl Found {
    /// The size an element without one of its own takes.
    pub(crate) fn size(&self) -> (i32, i32) {
        match self {
            Self::Stored { size, .. } | Self::Plugin { size, .. } => *size,
            Self::Video(shot) => shot.size,
        }
    }

    /// What the control bar says, for a video.
    pub(crate) fn bar(&self) -> Option<Bar> {
        match self {
            Self::Video(shot) => Some(shot.bar),
            _ => None,
        }
    }
}

impl Painter<'_, '_> {
    /// `CalculatedPath`: the address, or the file, which may be among the assets of the
    /// profile. What the profile may not name is refused here.
    pub(crate) fn origin(&self, image: &ImageProperties) -> Origin {
        // The C# takes anything that is not an address or a stream for a file.
        let relative =
            !matches!(image.image_type, ImageType::Url | ImageType::Rtsp) && image.relative_path;
        let written = match image.image_type {
            ImageType::Rtsp => &image.rtsp_url,
            ImageType::Url => &image.http_url,
            _ => &image.file_path,
        };
        let Some(written) = written.as_deref() else {
            return Origin::Nothing;
        };
        if written.is_empty() || written == "NO_IMAGE" {
            return Origin::Nothing;
        }
        let refused = |reason| Origin::Refused {
            source: written.to_owned(),
            reason,
        };
        // An element of the web goes to the web only. The original does not even keep
        // another value in that field (`ImageDisplayItem.HttpUrl`), so no file is read
        // from it there either. That of a stream goes to the network only, too.
        if image.image_type == ImageType::Url && !is_url(written) {
            return refused(NOT_WEB);
        }
        if image.image_type == ImageType::Rtsp && !is_url(written) && !is_stream(written) {
            return refused(NOT_STREAM);
        }
        if !relative {
            // Addresses of the web and streams are not files.
            let file = !is_url(written) && !is_stream(written);
            return if file && is_remote_or_device(written) {
                refused(NOT_LOCAL)
            } else {
                Origin::Path(written.to_owned())
            };
        }
        if !is_plain_name(written) {
            return refused(NOT_PLAIN);
        }
        match self.assets.as_ref() {
            Some(folder) => Origin::Asset(folder.join(written).to_string_lossy().into_owned()),
            None => Origin::Nothing,
        }
    }

    /// The picture of `origin`, asking for it to be loaded when it is not here.
    pub(crate) fn find(
        &mut self,
        origin: Origin,
        wanted: Wanted,
    ) -> Result<Option<Found>, RenderError> {
        let now = self.context.charts.now;
        let from_assets = matches!(origin, Origin::Asset(_));
        match origin {
            Origin::Nothing => Ok(None),
            Origin::Refused { source, reason } => {
                self.images.store.refuse(source, reason);
                Ok(None)
            }
            Origin::Path(key) | Origin::Asset(key) if video_location(&key).is_some() => {
                Ok(self.video(&key, wanted.volume))
            }
            Origin::Path(key) | Origin::Asset(key) => {
                let wanted = Wanted {
                    from_assets,
                    ..wanted
                };
                let asset = self.images.store.get(&key, wanted, now);
                let size = asset.map(|asset| asset.size());
                Ok(size.map(|size| Found::Stored { key, size }))
            }
            Origin::Plugin { plugin, image } => {
                let images = &mut *self.images;
                let Some(source) = images.plugins.as_deref() else {
                    return Ok(None);
                };
                let copied = plugin::copy(source, &plugin, &image, &mut images.pixels)?;
                Ok(copied.map(|(size, picture)| Found::Plugin { size, picture }))
            }
        }
    }

    /// The video at `key`, a local file; `None` while it is opened or when it cannot
    /// be played.
    fn video(&mut self, key: &str, volume: i32) -> Option<Found> {
        let now = self.context.charts.now;
        let shot = match video_location(key) {
            Some(VideoLocation::File) => self.images.videos.shot(key, volume, now),
            _ => Err(NOT_PLAYED),
        };
        match shot {
            Ok(shot) => shot.map(Found::Video),
            Err(reason) => {
                self.images.store.refuse(key.to_owned(), reason);
                None
            }
        }
    }

    /// `DrawImage` of a cached, plugin or video picture. `false` while there is nothing
    /// of it to draw yet, as for an SVG whose first drawing is on its way.
    pub(crate) fn put(
        &mut self,
        found: Found,
        place: &Placement,
        keep: bool,
    ) -> Result<bool, RenderError> {
        let size = (place.width, place.height);
        if size.0 <= 0 || size.1 <= 0 {
            return Ok(true);
        }
        let now = self.context.charts.now;
        match found {
            Found::Plugin { picture, .. } => {
                if let Some(picture) = picture {
                    let picture = plugin::resized(picture, size)?;
                    draw::picture(self.canvas, &picture, place);
                }
            }
            Found::Video(shot) => {
                let Some(picture) = shot.picture else {
                    return Ok(false);
                };
                draw::picture(self.canvas, &picture, place);
            }
            Found::Stored { key, .. } => match self.images.store.asset(&key) {
                Some(Asset::Raster(animation)) => {
                    let index = animation.frame_at(now);
                    let frame = animation.scaled(index, size, keep, now)?;
                    draw::picture(self.canvas, &frame, place);
                }
                Some(Asset::Svg(_)) => {
                    let fitted = ip_svg::fit(place.width, place.height);
                    match self.images.store.svg(&key, fitted, now) {
                        Drawing::Shown(rendition) => draw::svg(self.canvas, rendition, place),
                        Drawing::Loading => return Ok(false),
                        Drawing::Nothing => {}
                    }
                }
                Some(Asset::Failed) | None => {}
            },
        }
        Ok(true)
    }
}
