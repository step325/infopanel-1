//! The box a combination is pressed in (`HotkeyCapture`): it takes what is typed while
//! it has the focus.

use eframe::egui::{
    Align2, Event, EventFilter, Id, Key, Modifiers, Response, Sense, TextStyle, Ui, WidgetInfo,
    vec2,
};
use ip_model::Shortcut;

use super::names::name_of;
use crate::text::hotkeys as text;

/// What happened to the box in this frame.
pub(crate) struct Capture {
    /// It has just taken the focus.
    pub entered: bool,
    /// The combination pressed, modifiers or not.
    pub pressed: Option<Shortcut>,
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

/// `egui` turns Ctrl+C, X and V, and on Windows Shift+Insert and Shift+Delete, into
/// events of the clipboard: what was pressed is told back from them.
fn of_clipboard(event: &Event, held: Modifiers, windows: bool) -> Option<Shortcut> {
    let (shifted, plain) = match event {
        Event::Copy => ("Insert", "C"),
        Event::Cut => ("Delete", "X"),
        Event::Paste(_) => ("Insert", "V"),
        _ => return None,
    };
    let mut held = held;
    held.ctrl |= !held.shift;
    let name = if held.shift && !held.ctrl {
        shifted
    } else {
        plain
    };
    Some(shortcut(held, windows, name))
}

fn chord(event: &Event, held: Modifiers, windows: bool) -> Option<Shortcut> {
    if let Event::Key {
        key,
        physical_key,
        pressed: true,
        modifiers,
        ..
    } = event
    {
        return name_of(*key, *physical_key).map(|name| shortcut(*modifiers, windows, name));
    }
    of_clipboard(event, held, windows)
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

fn pressed(ui: &Ui, response: &Response, windows: impl FnOnce() -> bool) -> Option<Shortcut> {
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
    let windows = windows();
    let mut chords = events.iter().filter_map(|e| chord(e, held, windows));
    chords.next_back()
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
/// `windows` tells whether a Windows key is held, which `egui` never says.
pub(crate) fn capture_box(
    ui: &mut Ui,
    label: &str,
    shown: &str,
    windows: impl FnOnce() -> bool,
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
        let mut waiting = entered || ui.data(|data| data.get_temp(waiting_id).unwrap_or(false));
        let pressed = response
            .has_focus()
            .then(|| pressed(ui, &response, windows))
            .flatten();
        if pressed.is_some() {
            waiting = false;
            ui.ctx().request_repaint();
        }
        ui.data_mut(|data| data.insert_temp(waiting_id, waiting));
        let shown = if waiting && response.has_focus() {
            text::WAITING
        } else {
            shown
        };
        paint(ui, &response, shown);
        response.widget_info(|| WidgetInfo::text_edit(ui.is_enabled(), shown, shown, ""));
        let _ = response.labelled_by(name);
        Capture { entered, pressed }
    })
    .inner
}
