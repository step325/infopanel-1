//! The box a combination is pressed in (`HotkeyCapture`): it takes what is typed while
//! it has the focus.

use eframe::egui::{Align2, EventFilter, Id, Response, Sense, TextStyle, Ui, WidgetInfo, vec2};
use ip_model::Shortcut;

use super::taken::taken;
use crate::Backend;
use crate::text::hotkeys as text;
use crate::widgets::help;

/// What happened to the box in this frame.
pub(crate) struct Capture {
    /// It has just taken the focus.
    pub entered: bool,
    /// The combination pressed, modifiers or not.
    pub pressed: Option<Shortcut>,
}

/// Tab, the arrows and Escape are for the box, not to move the focus.
fn lock_focus(ui: &Ui, response: &Response) {
    let filter = EventFilter {
        tab: true,
        horizontal_arrows: true,
        vertical_arrows: true,
        escape: true,
    };
    ui.memory_mut(|memory| memory.set_focus_lock_filter(response.id, filter));
}

fn paint(ui: &Ui, response: &Response, shown: &str) {
    let visuals = ui.visuals();
    let fill = if response.has_focus() {
        visuals.selection.bg_fill
    } else {
        visuals.extreme_bg_color
    };
    let painter = ui.painter();
    painter.rect_filled(response.rect, 3.0, fill);
    let at = response.rect.left_center() + vec2(4.0, 0.0);
    let font = TextStyle::Body.resolve(ui.style());
    painter.text(at, Align2::LEFT_CENTER, shown, font, visuals.text_color());
}

/// A labelled box that shows `shown`, and while it waits for a combination says so.
/// `backend` tells what `egui` does not: see [`Backend::take_pressed_key`].
pub(crate) fn capture_box(
    ui: &mut Ui,
    label: &str,
    shown: &str,
    backend: &mut dyn Backend,
) -> Capture {
    ui.horizontal(|ui| {
        let name: Id = ui.label(label).id;
        let size = vec2(260.0, ui.spacing().interact_size.y);
        let (_, response) = ui.allocate_exact_size(size, Sense::click());
        if response.clicked() {
            response.request_focus();
        }
        if response.clicked_elsewhere() {
            response.surrender_focus();
        }
        let entered = response.gained_focus();
        let waiting_id = response.id.with("waiting");
        let guessed_id = response.id.with("guessed");
        let kept = |id| ui.data(|data| data.get_temp(id).unwrap_or(false));
        let mut waiting = entered || kept(waiting_id);
        let mut guessed = !entered && kept(guessed_id);
        let has_focus = response.has_focus();
        if has_focus {
            lock_focus(ui, &response);
        }
        let taken = has_focus
            .then(|| taken(ui, &response, backend, entered))
            .flatten();
        if let Some(taken) = &taken {
            (waiting, guessed) = (false, taken.guessed);
            ui.ctx().request_repaint();
        }
        ui.data_mut(|data| data.insert_temp(waiting_id, waiting));
        ui.data_mut(|data| data.insert_temp(guessed_id, guessed));
        let shown = if waiting && response.has_focus() {
            text::WAITING
        } else {
            shown
        };
        paint(ui, &response, shown);
        response.widget_info(|| WidgetInfo::text_edit(ui.is_enabled(), shown, shown, ""));
        let focused = response.has_focus();
        let _ = response.labelled_by(name);
        if guessed && focused {
            help(ui, text::KEYPAD_GUESSED);
        }
        let pressed = taken.map(|taken| taken.shortcut);
        Capture { entered, pressed }
    })
    .inner
}
