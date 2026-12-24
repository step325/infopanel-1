//! The defaults of the items and how the profile is drawn.

use eframe::egui::{Checkbox, Ui};
use ip_model::Profile;

use crate::number::{Rule, Target, field};
use crate::pages::Screen;
use crate::text::profiles as text;
use crate::widgets::{choice, color_field, help, section};

fn fonts_sizes(ui: &mut Ui, profile: &Profile) {
    let size = Target::Profile(profile.guid, |p, v| p.font_size = v as i32);
    let rule = Rule::size(i32::MAX);
    field(ui, text::FONT_SIZE, rule, profile.font_size.into(), size);
    let scale = Target::Profile(profile.guid, |p, v| p.font_scale = v as f32);
    let rule = Rule::new(0.1, 10.0).step(0.01).large(0.1).decimals(2);
    field(ui, text::FONT_SCALE, rule, profile.font_scale.into(), scale);
}

pub(crate) fn show(ui: &mut Ui, screen: &mut Screen<'_>, profile: &mut Profile) {
    section(ui, text::APPEARANCE);
    color_field(ui, text::BACKGROUND, &mut profile.background_color);
    color_field(ui, text::TEXT_COLOR, &mut profile.color);
    // A font this computer lacks stays the profile's until another is chosen.
    let fonts = screen.view.fonts.iter().map(|f| (f.clone(), f.clone()));
    let shown = profile.font.clone();
    choice(ui, text::FONT, &mut profile.font, shown, fonts);
    fonts_sizes(ui, profile);
    section(ui, text::RENDERING);
    // The saved value stays, for the programs that have the mode.
    ui.add_enabled(false, Checkbox::new(&mut profile.open_gl, text::OPEN_GL));
    help(ui, text::OPEN_GL_OFF);
    ui.checkbox(&mut profile.show_fps, text::SHOW_FPS);
}
