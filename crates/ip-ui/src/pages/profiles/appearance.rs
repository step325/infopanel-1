//! The defaults of the items and how the profile is drawn.

use eframe::egui::Ui;
use ip_model::Profile;

use crate::pages::Screen;
use crate::text::profiles as text;
use crate::widgets::{choice, color_field, fine_number, section, size_on_leaving};

pub(crate) fn show(ui: &mut Ui, screen: &mut Screen<'_>, profile: &mut Profile) {
    section(ui, text::APPEARANCE);
    color_field(ui, text::BACKGROUND, &mut profile.background_color);
    color_field(ui, text::TEXT_COLOR, &mut profile.color);
    // A font this computer lacks stays the profile's until another is chosen.
    let fonts = screen.view.fonts.iter().map(|f| (f.clone(), f.clone()));
    let shown = profile.font.clone();
    choice(ui, text::FONT, &mut profile.font, shown, fonts);
    size_on_leaving(ui, text::FONT_SIZE, &mut profile.font_size, i32::MAX);
    fine_number(ui, text::FONT_SCALE, &mut profile.font_scale, 0.1..=10.0);
    section(ui, text::RENDERING);
    // Only this one is off with the profile (`ProfilesPage.xaml:549`).
    ui.add_enabled_ui(profile.active, |ui| {
        ui.checkbox(&mut profile.open_gl, text::OPEN_GL);
    });
    ui.checkbox(&mut profile.show_fps, text::SHOW_FPS);
}
