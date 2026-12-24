//! The list of the images of a gauge (`CustomProperties.xaml.cs:64-184`).

use eframe::egui::{Button, ScrollArea, Ui};
use ip_model::{GaugeImage, GaugeItem, ImageItem};

use super::super::chart::At;
use super::super::{pick, thumbnail};
use crate::Notice;
use crate::pages::Screen;
use crate::text::media as text;
use crate::widgets::help;

/// The most images a gauge is given.
const MOST: usize = 101;
/// `MaxHeight` of the list.
const HEIGHT: f32 = 220.0;
/// `Width` and `Height` of the picture of a row.
const SMALL: [u32; 2] = [35, 35];

/// The values the image at `index` of `count` stands for
/// (`CustomStepIndexConverter.cs:13-50`).
fn step_label(index: usize, count: usize) -> String {
    if index + 1 >= count {
        return "≤100%".to_owned();
    }
    let step = 100.0 / (count - 1) as f64;
    let start = (index as f64 * step).ceil() as i64;
    format!("≤{}%", start + step as i64 - 1)
}

/// An image of the profile, as the dialog of the gauge makes it.
fn asset(name: String) -> GaugeImage {
    let mut image = ImageItem::default();
    image.base.name.clone_from(&name);
    image.image.file_path = Some(name);
    image.image.relative_path = true;
    GaugeImage::Image(image)
}

/// The chosen files take the place of the whole list. A choice from which nothing can
/// be taken leaves it as it was; the original empties it.
fn select(screen: &mut Screen<'_>, at: At, item: &mut GaugeItem) {
    let files = screen.backend.pick_files(&pick::GAUGE);
    if files.len() > MOST {
        let notice = Notice::error(text::TOO_MANY_TITLE, text::TOO_MANY);
        screen.state.notify(notice);
        return;
    }
    let images: Vec<GaugeImage> = files
        .iter()
        .filter_map(|file| pick::bring(screen, at.0, file, &pick::GAUGE))
        .map(asset)
        .collect();
    if !images.is_empty() {
        item.images = images;
    }
}

fn buttons(ui: &mut Ui, screen: &mut Screen<'_>, at: At, item: &mut GaugeItem) {
    let picks = &mut screen.view.design.images;
    let any = item.images.iter().any(|image| picks.holds(image));
    let chosen = ui
        .horizontal_wrapped(|ui| {
            let select = ui.button(text::SELECT_IMAGES).clicked();
            let up = Button::new(text::MOVE_IMAGE_UP);
            if ui.add_enabled(any, up).clicked() {
                picks.shift(&mut item.images, true);
            }
            let down = Button::new(text::MOVE_IMAGE_DOWN);
            if ui.add_enabled(any, down).clicked() {
                picks.shift(&mut item.images, false);
            }
            let delete = Button::new(text::DELETE_IMAGES);
            if ui.add_enabled(any, delete).clicked() {
                picks.delete(&mut item.images);
            }
            select
        })
        .inner;
    if chosen {
        select(screen, at, item);
    }
}

/// The picture of an image, then its file, which picks it.
fn row(ui: &mut Ui, screen: &mut Screen<'_>, at: At, image: &GaugeImage, picked: bool) -> bool {
    let GaugeImage::Image(it) = image else {
        ui.weak(text::NOT_AN_IMAGE);
        return false;
    };
    let path = it.image.file_path.as_deref().unwrap_or_default();
    let source = thumbnail::of_image(&it.image);
    thumbnail::show(ui, screen, at, &text::picture_of(path), source, SMALL);
    ui.add(Button::selectable(picked, path)).clicked()
}

fn list(ui: &mut Ui, screen: &mut Screen<'_>, at: At, images: &[GaugeImage]) {
    let modifiers = ui.input(|input| input.modifiers);
    ui.strong(text::STEP);
    ScrollArea::vertical()
        .id_salt("gauge images")
        .max_height(HEIGHT)
        .show(ui, |ui| {
            for (index, image) in images.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(step_label(index, images.len()));
                    let picked = screen.view.design.images.holds(image);
                    if row(ui, screen, at, image, picked) {
                        let picks = &mut screen.view.design.images;
                        picks.click(images, index, modifiers.command, modifiers.shift);
                    }
                });
            }
        });
}

pub(super) fn show(ui: &mut Ui, screen: &mut Screen<'_>, at: At, item: &mut GaugeItem) {
    help(ui, text::IMAGES_HINT);
    buttons(ui, screen, at, item);
    list(ui, screen, at, &item.images);
}

#[cfg(test)]
mod tests {
    use super::step_label;

    // Observed: tools/oracle/gauge-steps runs the arithmetic of the C# converter.
    #[test]
    fn the_steps_are_those_of_the_original() {
        let observed: [(usize, &str); 6] = [
            (1, "≤100%"),
            (2, "≤99% ≤100%"),
            (3, "≤49% ≤99% ≤100%"),
            (4, "≤32% ≤66% ≤99% ≤100%"),
            (7, "≤15% ≤32% ≤49% ≤65% ≤82% ≤99% ≤100%"),
            (8, "≤13% ≤28% ≤42% ≤56% ≤71% ≤85% ≤99% ≤100%"),
        ];
        let all = |count| {
            let labels: Vec<_> = (0..count).map(|at| step_label(at, count)).collect();
            labels.join(" ")
        };
        for (count, labels) in observed {
            assert_eq!(all(count), labels, "{count}");
        }
        let most: Vec<_> = (0..=100).map(|n| format!("≤{n}%")).collect();
        assert_eq!(all(101), most.join(" "));
    }
}
