//! The box a combination is pressed in (`HotkeyCapture`): it takes what is typed while
//! it has the focus.

use eframe::egui::{
    Align2, Event, EventFilter, Id, Key, Modifiers, Response, Sense, TextStyle, Ui, WidgetInfo,
    vec2,
};
use ip_model::Shortcut;

use super::events::chord;
use super::virtual_codes::name_of_code;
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

/// What the box took, and whether its name may be that of another one.
struct Taken {
    shortcut: Shortcut,
    guessed: bool,
}

fn shortcut(held: Modifiers, windows: bool, name: &str) -> Shortcut {
    let modifiers = ip_model::Modifiers {
        alt: held.alt,
        control: held.ctrl || held.command,
        shift: held.shift,
        windows,
    };
    Shortcut {
        modifiers: modifiers.to_xml(),
        key: name.to_owned(),
    }
}

/// Whether `egui-winit` gives this name both on the keypad and on the main keyboard.
fn on_the_keypad_too(name: &str) -> bool {
    let digit = name
        .strip_prefix('D')
        .is_some_and(|d| d.parse::<u8>().is_ok());
    let signs = ["OemPlus", "OemMinus", "OemPeriod", "OemComma", "Oem2"];
    digit || signs.contains(&name)
}

/// Tab and Escape alone leave the box.
fn leaves(events: &[Event]) -> bool {
    events.iter().any(|event| {
        matches!(
            event,
            Event::Key { key: Key::Tab | Key::Escape, pressed: true, modifiers, .. }
                if modifiers.is_none()
        )
    })
}

/// The combination of this round. `entered` drops the code of what was pressed before
/// the box had the focus.
fn taken(ui: &Ui, response: &Response, backend: &mut dyn Backend, entered: bool) -> Option<Taken> {
    let filter = EventFilter {
        tab: true,
        horizontal_arrows: true,
        vertical_arrows: true,
        escape: true,
    };
    ui.memory_mut(|memory| memory.set_focus_lock_filter(response.id, filter));
    let (events, held) = ui.input(|input| (input.events.clone(), input.modifiers));
    if leaves(&events) {
        response.surrender_focus();
        return None;
    }
    let code = backend.take_pressed_key().filter(|_| !entered);
    let told = code.and_then(name_of_code);
    let seen = events.iter().filter_map(|e| chord(e, held)).next_back();
    let held = seen.map_or(held, |(modifiers, _)| modifiers);
    let name = told.or(seen.map(|(_, name)| name))?;
    Some(Taken {
        shortcut: shortcut(held, backend.windows_key_down(), name),
        guessed: told.is_none() && on_the_keypad_too(name),
    })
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
/// `backend` tells what `egui` does not: the virtual-key code and the Windows key.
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
