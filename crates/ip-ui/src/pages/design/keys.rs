//! What the keyboard does on the page. As in the original the arrows and Delete act when
//! they are let go, and nothing acts while a box, an open list or a menu has the
//! keyboard.

use std::time::Instant;

use eframe::egui::{Context, Event, Key, Modifiers, Popup};
use ip_editor::EditKey;
use ip_model::Guid;

use crate::pages::Screen;

/// The edit an event of the keyboard asks for.
fn meaning(event: &Event) -> Option<EditKey> {
    let Event::Key {
        key,
        pressed,
        modifiers,
        ..
    } = event
    else {
        return None;
    };
    if *pressed {
        return history(*key, *modifiers);
    }
    Some(match key {
        Key::Delete => EditKey::Delete,
        Key::ArrowUp => EditKey::Up,
        Key::ArrowDown => EditKey::Down,
        Key::ArrowLeft => EditKey::Left,
        Key::ArrowRight => EditKey::Right,
        _ => return None,
    })
}

/// Ctrl+Z, Ctrl+Y and Ctrl+Shift+Z, which act when pressed.
fn history(key: Key, held: Modifiers) -> Option<EditKey> {
    match key {
        _ if !held.command => None,
        Key::Z if held.shift => Some(EditKey::Redo),
        Key::Z => Some(EditKey::Undo),
        Key::Y => Some(EditKey::Redo),
        _ => None,
    }
}

fn is_arrow(key: EditKey) -> bool {
    matches!(
        key,
        EditKey::Up | EditKey::Down | EditKey::Left | EditKey::Right
    )
}

pub(super) fn handle(ctx: &Context, screen: &mut Screen<'_>, guid: Guid) {
    if ctx.text_edit_focused() || Popup::is_any_open(ctx) || screen.view.dialog.is_some() {
        return;
    }
    let mut asked: Vec<EditKey> =
        ctx.input(|input| input.events.iter().filter_map(meaning).collect());
    // With a control focused the arrows move the focus among the controls.
    if ctx.memory(|memory| memory.focused().is_some()) {
        asked.retain(|key| !is_arrow(*key));
    }
    let step = screen.view.design.step;
    let Some(session) = screen.state.sessions.get_mut(&guid) else {
        return;
    };
    for key in asked {
        session.key(key, step, Instant::now());
    }
}
