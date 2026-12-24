//! Where the picture comes from: a file of the profile, a web address or a stream.

use eframe::egui::{Color32, Ui};
use ip_eval::{Locale, http_image_address};
use ip_model::{DisplayItem, Guid, HttpImageItem, ImageProperties, ImageType};

use super::super::chart::{self, At};
use super::super::pick;
use super::{image_of, parts};
use crate::number::{Rule, line};
use crate::pages::Screen;
use crate::refusal::{self, Refusal, STREAM, WEB, has_scheme};
use crate::text::media as text;
use crate::widgets::{help, read_only};

/// What the setters of `HttpUrl` and `RtspUrl` take: nothing, or an address of theirs.
fn taken(typed: &str, schemes: [&str; 2]) -> Option<String> {
    (typed.is_empty() || has_scheme(typed, schemes)).then(|| typed.to_owned())
}

fn web_address(ui: &mut Ui, at: At, value: &str) {
    line(ui, text::HTTP_URL, value, at, |item, typed| {
        if let (Some(image), Some(url)) = (image_of(item), taken(typed, WEB)) {
            image.http_url = Some(url);
        }
    });
    help(ui, text::TAB_TO_APPLY);
}

fn stream_address(ui: &mut Ui, at: At, value: &str) {
    line(ui, text::RTSP_URL, value, at, |item, typed| {
        if let (Some(image), Some(url)) = (image_of(item), taken(typed, STREAM)) {
            image.rtsp_url = Some(url);
        }
    });
    help(ui, text::TAB_TO_APPLY);
}

fn refresh(ui: &mut Ui, at: At, seconds: i32) {
    let rule = Rule::whole(0, i32::MAX);
    chart::number(ui, at, text::REFRESH, rule, seconds.into(), |item, v| {
        image_of(item)
            .into_iter()
            .for_each(|image| image.refresh_interval = v as i32);
    });
    help(ui, text::REFRESH_HINT);
}

/// `CalculatedPath` of a file: among the assets of the profile, or as written.
fn shown_path(screen: &Screen<'_>, guid: Guid, image: &ImageProperties) -> String {
    match image.file_path.as_deref() {
        Some(file) if image.relative_path => {
            let assets = screen.state.store.dir().assets(&guid);
            assets.join(file).display().to_string()
        }
        file => file.unwrap_or_default().to_owned(),
    }
}

fn file(ui: &mut Ui, screen: &mut Screen<'_>, guid: Guid, item: &mut DisplayItem) {
    let Some((base, image)) = parts(item) else {
        return;
    };
    read_only(ui, text::PATH, &shown_path(screen, guid, image));
    if !ui.button(text::SELECT_MEDIA).clicked() {
        return;
    }
    let Some(chosen) = screen.backend.pick_file(&pick::MEDIA) else {
        return;
    };
    if let Some(name) = pick::bring(screen, guid, &chosen, &pick::MEDIA) {
        base.name.clone_from(&name);
        image.file_path = Some(name);
        image.relative_path = true;
    }
}

fn said(ui: &mut Ui, refusal: Option<Refusal>) {
    if let Some(refusal) = refusal {
        ui.colored_label(Color32::from_rgb(218, 54, 51), refusal.reason());
    }
}

/// The address the sensor of an HTTP image gives now.
pub(in crate::pages::design::properties) fn sensor_address(
    screen: &Screen<'_>,
    http: &HttpImageItem,
) -> Option<String> {
    let locale = Locale {
        name: Default::default(),
        numbers: screen.state.numbers.clone(),
        dates: screen.state.dates.clone(),
    };
    http_image_address(http, &screen.state.sensors.readings, &locale)
}

/// That address, which cannot be typed over.
fn from_sensor(ui: &mut Ui, screen: &Screen<'_>, at: At, item: &DisplayItem) {
    let DisplayItem::HttpImage(http) = item else {
        return;
    };
    let address = sensor_address(screen, http);
    read_only(ui, text::HTTP_URL, address.as_deref().unwrap_or_default());
    said(ui, address.as_deref().and_then(refusal::from_sensor));
    refresh(ui, at, http.image.refresh_interval);
}

pub(super) fn show(ui: &mut Ui, screen: &mut Screen<'_>, at: At, item: &mut DisplayItem) {
    if matches!(item, DisplayItem::HttpImage(_)) {
        from_sensor(ui, screen, at, item);
        return;
    }
    let Some(image) = image_of(item) else {
        return;
    };
    match image.image_type {
        ImageType::Url => {
            web_address(ui, at, image.http_url.as_deref().unwrap_or_default());
            refresh(ui, at, image.refresh_interval);
        }
        ImageType::Rtsp => {
            stream_address(ui, at, image.rtsp_url.as_deref().unwrap_or_default());
        }
        _ => file(ui, screen, at.0, item),
    }
    said(ui, image_of(item).and_then(|image| refusal::image(image)));
}
