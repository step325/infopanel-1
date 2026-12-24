//! What every item has (`CommonProperties.xaml`): the arrows move all the selected ones
//! that are not locked by the step, the boxes change the position of the first.

use std::time::Instant;

use eframe::egui::{Button, Ui};
use ip_editor::{Arrow, EditSession, ItemId, base_mut};
use ip_model::{DisplayItem, Guid};

use crate::number::{Rule, Target, field};
use crate::pages::Screen;
use crate::text::properties as text;

/// A coordinate, truncated as `(int)` does (`CommonProperties.xaml.cs:107-129`). The
/// arrows step it by the step of the move buttons.
fn coordinate(ui: &mut Ui, label: &str, step: i32, value: i32, target: Target) {
    let rule = Rule::whole(i32::MIN, i32::MAX)
        .step(step.into())
        .while_typing();
    field(ui, label, rule, value.into(), target);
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

pub(super) fn show(ui: &mut Ui, screen: &mut Screen<'_>, at: (Guid, ItemId), item: &DisplayItem) {
    let Some(base) = item.base() else {
        return;
    };
    let (guid, id) = at;
    let step = screen.view.design.step.pixels();
    let x = Target::Item(guid, id, |item, v| {
        base_mut(item)
            .into_iter()
            .for_each(|base| base.x = v as i32);
    });
    coordinate(ui, text::POSITION_X, step, base.x, x);
    let y = Target::Item(guid, id, |item, v| {
        base_mut(item)
            .into_iter()
            .for_each(|base| base.y = v as i32);
    });
    coordinate(ui, text::POSITION_Y, step, base.y, y);
    // The arrows change the session, not the copy the panels work on.
    arrows(ui, screen, guid);
}
