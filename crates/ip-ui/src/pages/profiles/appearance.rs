//! The defaults of the items and how the profile is drawn.

use eframe::egui::{DragValue, Ui};
use ip_model::Profile;

use crate::pages::Screen;
use crate::text::profiles as text;
use crate::widgets::{choice, color_field, number, section};

pub(crate) fn show(ui: &mut Ui, screen: &mut Screen<'_>, profile: &mut Profile) {
    section(ui, text::APPEARANCE);
    color_field(ui, text::BACKGROUND, &mut profile.background_color);
    color_field(ui, text::TEXT_COLOR, &mut profile.color);
    // A font this computer lacks stays the profile's until another is chosen.
    let fonts = screen.view.fonts.iter().map(|f| (f.clone(), f.clone()));
    let shown = profile.font.clone();
    choice(ui, text::FONT, &mut profile.font, shown, fonts);
    number(
        ui,
        text::FONT_SIZE,
        &mut profile.font_size,
        i32::MIN..=i32::MAX,
    );
    ui.horizontal(|ui| {
        let label = ui.label(text::FONT_SCALE).id;
        let scale = DragValue::new(&mut profile.font_scale)
            .range(0.1..=10.0)
            .speed(0.01)
            .clamp_existing_to_range(false);
        ui.add(scale).labelled_by(label);
    });
    section(ui, text::RENDERING);
    ui.checkbox(&mut profile.open_gl, text::OPEN_GL);
    ui.checkbox(&mut profile.show_fps, text::SHOW_FPS);
}
