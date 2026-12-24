//! The picture an image element or a gauge shows: where it is, and how it is drawn.

use ip_model::{ImageProperties, ImageType};
use skia_safe::Image;

use super::asset::Asset;
use super::draw::{self, Placement};
use super::plugin;
use super::source::{Origin, is_video};
use super::store::Wanted;
use crate::RenderError;
use crate::placement::mirror;
use crate::scene::Painter;

/// A picture ready to be drawn.
pub(crate) enum Found {
    /// In the cache, under this key.
    Stored { key: String, size: (i32, i32) },
    Plugin {
        size: (i32, i32),
        picture: Option<Image>,
    },
}

impl Found {
    /// The size an element without one of its own takes.
    pub(crate) fn size(&self) -> (i32, i32) {
        match self {
            Self::Stored { size, .. } | Self::Plugin { size, .. } => *size,
        }
    }
}

impl Painter<'_, '_> {
    /// `CalculatedPath`: the address, or the file, which may be among the assets of the
    /// profile.
    pub(crate) fn origin(&self, image: &ImageProperties) -> Origin {
        let path = match image.image_type {
            ImageType::Rtsp => image.rtsp_url.clone(),
            ImageType::Url => image.http_url.clone(),
            // The C# takes anything else for a file.
            _ if !image.relative_path => image.file_path.clone(),
            _ => image.file_path.as_ref().and_then(|name| {
                let folder = self.assets.as_ref()?;
                Some(folder.join(name).to_string_lossy().into_owned())
            }),
        };
        match path {
            Some(path) if !path.is_empty() && path != "NO_IMAGE" => Origin::Path(path),
            _ => Origin::Nothing,
        }
    }

    /// The picture of `origin`, asking for it to be loaded when it is not here.
    pub(crate) fn find(
        &mut self,
        origin: Origin,
        wanted: Wanted,
    ) -> Result<Option<Found>, RenderError> {
        let now = self.context.charts.now;
        match origin {
            Origin::Nothing => Ok(None),
            Origin::Path(key) if is_video(&key) => Err(RenderError::NotDrawnYet("video")),
            Origin::Path(key) => {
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

    /// `DrawImage` of a cached or plugin picture.
    pub(crate) fn put(
        &mut self,
        found: Found,
        place: &Placement,
        keep: bool,
    ) -> Result<(), RenderError> {
        let size = (place.width, place.height);
        if size.0 <= 0 || size.1 <= 0 {
            return Ok(());
        }
        let now = self.context.charts.now;
        match found {
            Found::Plugin { picture, .. } => {
                if let Some(picture) = picture {
                    let picture = plugin::resized(picture, size)?;
                    draw::picture(self.canvas, &picture, place);
                }
            }
            Found::Stored { key, .. } => match self.images.store.asset(&key) {
                Some(Asset::Raster(animation)) => {
                    let index = animation.frame_at(now);
                    let frame = animation.scaled(index, size, keep, now)?;
                    draw::picture(self.canvas, &frame, place);
                }
                Some(Asset::Svg(drawing)) => {
                    self.canvas.save();
                    if place.flip_x {
                        let half = (place.width as f32 / 2.0, place.height as f32 / 2.0);
                        let pivot = (place.x as f32 + half.0, place.y as f32 + half.1);
                        mirror(self.canvas, pivot.into());
                    }
                    drawing.draw(self.canvas, place.x, place.y, size, place.rotation);
                    self.canvas.restore();
                }
                Some(Asset::Failed) | None => {}
            },
        }
        Ok(())
    }
}
