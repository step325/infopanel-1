//! What every item has (`CommonProperties.xaml`): the arrows move all the selected ones
//! that are not locked by the step, the boxes change the position of the first.

use std::time::Instant;

use eframe::egui::{Button, DragValue, Ui};
use ip_editor::{Arrow, EditSession, base_mut};
use ip_model::{DisplayItem, Guid};

use crate::pages::Screen;
use crate::text::properties as text;
use crate::widgets::typed_number;

/// A coordinate, truncated as `(int)` does (`CommonProperties.xaml.cs:107-129`).
fn coordinate(ui: &mut Ui, label: &str, value: &mut i32) {
    ui.horizontal(|ui| {
        let name = ui.label(label).id;
        let mut typed = f64::from(*value);
        let drag = DragValue::new(&mut typed)
            .max_decimals(1)
            .custom_parser(typed_number);
        if ui.add(drag).labelled_by(name).changed() {
            // Saturates at the limits of the number.
            *value = typed.trunc() as i32;
        }
    });
}

fn arrows(ui: &mut Ui, screen: &mut Screen<'_>, guid: Guid) {
    let step = screen.view.design.step;
    let session = screen.state.sessions.get(&guid);
    let movable = session.is_some_and(EditSession::panel_can_move);
    let mut asked = None;
    ui.horizontal(|ui| {
        for (label, arrow) in [
            (text::MOVE_LEFT, Arrow::Left),
            (text::MOVE_RIGHT, Arrow::Right),
            (text::MOVE_UP, Arrow::Up),
            (text::MOVE_DOWN, Arrow::Down),
        ] {
            let button = ui.add_enabled(movable, Button::new(label));
            if button.on_disabled_hover_text(text::LOCKED_STAY).clicked() {
                asked = Some(arrow);
            }
        }
        if ui.button(format!("{} px", step.pixels())).clicked() {
            screen.view.design.step = step.next();
        }
    });
    if let Some(arrow) = asked
        && let Some(session) = screen.state.sessions.get_mut(&guid)
    {
        session.nudge_from_panel(arrow, step, Instant::now());
    }
}

pub(super) fn show(ui: &mut Ui, screen: &mut Screen<'_>, guid: Guid, item: &mut DisplayItem) {
    let Some(base) = base_mut(item) else {
        return;
    };
    coordinate(ui, text::POSITION_X, &mut base.x);
    coordinate(ui, text::POSITION_Y, &mut base.y);
    // The arrows change the session, not the copy the panels work on.
    arrows(ui, screen, guid);
}
