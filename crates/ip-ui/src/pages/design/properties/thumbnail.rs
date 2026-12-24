//! A picture of a panel: it asks the program for it and draws what arrived
//! (`ImageProperties.xaml:307`, `CustomProperties.xaml:240,348`).

use eframe::egui::{Role, Sense, Ui, Vec2, WidgetInfo};
use ip_model::{DisplayItem, ImageProperties, ImageType};

use super::At;
use super::image::sensor_address;
use crate::pages::Screen;
use crate::picture::paint;
use crate::refusal;
use crate::{PictureSource, Thumbnail};

/// What a picture or a video of a panel is read from; nothing for what is not opened.
pub(super) fn of_image(image: &ImageProperties) -> Option<PictureSource> {
    if refusal::image(image).is_some() {
        return None;
    }
    let written = match image.image_type {
        ImageType::Rtsp => &image.rtsp_url,
        ImageType::Url => &image.http_url,
        _ => &image.file_path,
    };
    let written = written.as_deref()?.to_owned();
    if written.is_empty() || written == "NO_IMAGE" {
        return None;
    }
    Some(match image.image_type {
        ImageType::Url | ImageType::Rtsp => PictureSource::Address(written),
        _ if image.relative_path => PictureSource::Asset(written),
        _ => PictureSource::File(written),
    })
}

/// What an item of the image panel shows now.
pub(super) fn of_item(screen: &Screen<'_>, item: &DisplayItem) -> Option<PictureSource> {
    match item {
        DisplayItem::Image(it) => of_image(&it.image),
        DisplayItem::SensorImage(it) => of_image(&it.image),
        DisplayItem::HttpImage(it) => {
            let address = sensor_address(screen, it)?;
            let taken = !address.is_empty() && refusal::from_sensor(&address).is_none();
            taken.then_some(PictureSource::Address(address))
        }
        _ => None,
    }
}

/// A box of `size` points named `label`, with the picture of `source` once it is there.
pub(super) fn show(
    ui: &mut Ui,
    screen: &mut Screen<'_>,
    at: At,
    label: &str,
    source: Option<PictureSource>,
    size: [u32; 2],
) {
    let room = Vec2::new(size[0] as f32, size[1] as f32);
    let (area, response) = ui.allocate_exact_size(room, Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Image, true, label));
    ui.painter()
        .rect_filled(area, 2.0, ui.visuals().extreme_bg_color);
    let Some(source) = source else {
        return;
    };
    let asked = Thumbnail {
        profile: at.0,
        source,
        size,
    };
    if let Some(frame) = screen.state.thumbnails.get(&asked)
        && let Some(texture) = screen.view.thumbnails.texture(ui.ctx(), &asked, frame)
    {
        paint(ui, area, texture);
    }
    screen.state.want_thumbnail(asked);
}
