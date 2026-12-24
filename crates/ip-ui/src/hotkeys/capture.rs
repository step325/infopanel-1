//! The box a combination is pressed in (`HotkeyCapture`): it takes what is typed while
//! it has the focus.

use std::sync::atomic::Ordering;

use eframe::egui::{Align2, EventFilter, Id, Response, Sense, TextStyle, Ui, WidgetInfo, vec2};
use ip_model::Shortcut;

use super::taken::taken;
use crate::pages::Screen;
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

/// Whether the box takes the focus in this round: it has it, and had not in the round
/// before. `gained_focus` of `egui` is not told of a focus given at the end of a round, as
/// an arrow gives it.
fn enters(ui: &Ui, response: &Response) -> bool {
    let id = response.id.with("focused");
    let now = ui.ctx().cumulative_pass_nr();
    let before: Option<u64> = ui.data(|data| data.get_temp(id));
    if !response.has_focus() {
        return false;
    }
    ui.data_mut(|data| data.insert_temp(id, now));
    before.is_none_or(|before| before + 1 < now)
}

fn state_ids(response: &Response) -> [Id; 2] {
    ["waiting", "guessed"].map(|name| response.id.with(name))
}

/// Whether the box waits for a combination, and whether the name it took is a guess.
fn state_of(ui: &Ui, response: &Response, entered: bool) -> (bool, bool) {
    let [waiting, guessed] = state_ids(response);
    let kept = |id| ui.data(|data| data.get_temp(id).unwrap_or(false));
    (entered || kept(waiting), !entered && kept(guessed))
}

fn keep_state(ui: &Ui, response: &Response, (waiting, guessed): (bool, bool)) {
    let ids = state_ids(response);
    for (id, value) in ids.into_iter().zip([waiting, guessed]) {
        ui.data_mut(|data| data.insert_temp(id, value));
    }
}

/// A labelled box that shows `shown`, and while it waits for a combination says so.
/// The backend tells what `egui` does not: see [`crate::Backend::take_pressed_key`].
pub(crate) fn capture_box(
    ui: &mut Ui,
    label: &str,
    shown: &str,
    screen: &mut Screen<'_>,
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
        let entered = enters(ui, &response);
        let (mut waiting, mut guessed) = state_of(ui, &response, entered);
        let has_focus = response.has_focus();
        if has_focus {
            lock_focus(ui, &response);
        }
        let taken = has_focus
            .then(|| taken(ui, &response, screen, entered))
            .flatten();
        if let Some(taken) = &taken {
            (waiting, guessed) = (false, taken.guessed);
            ui.ctx().request_repaint();
        }
        keep_state(ui, &response, (waiting, guessed));
        let shown = if waiting && response.has_focus() {
            text::WAITING
        } else {
            shown
        };
        paint(ui, &response, shown);
        response.widget_info(|| WidgetInfo::text_edit(ui.is_enabled(), shown, shown, ""));
        let focused = response.has_focus();
        if focused {
            screen.state.listening.store(true, Ordering::SeqCst);
        }
        let _ = response.labelled_by(name);
        if guessed && focused {
            help(ui, text::KEYPAD_GUESSED);
        }
        let pressed = taken.map(|taken| taken.shortcut);
        Capture { entered, pressed }
    })
    .inner
}
