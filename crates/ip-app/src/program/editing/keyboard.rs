//! `Window_KeyUp`: the arrows and Delete act when let go, on the selection of the edited
//! profile whatever overlay window has the keyboard.

use std::time::Instant;

use ip_editor::EditKey;
use ip_overlay::{Key, KeyEvent};
use ip_ui::AppState;

use super::Editing;

fn meaning(event: KeyEvent) -> Option<EditKey> {
    // With Alt held WPF reports a system key, which the original does not answer to.
    if event.pressed || event.modifiers.alt {
        return None;
    }
    Some(match event.key {
        Key::Delete => EditKey::Delete,
        Key::Up => EditKey::Up,
        Key::Down => EditKey::Down,
        Key::Left => EditKey::Left,
        Key::Right => EditKey::Right,
        Key::Other(_) => return None,
    })
}

impl Editing {
    pub(in crate::program) fn key(&mut self, state: &mut AppState, event: KeyEvent) {
        let Some(key) = meaning(event) else {
            return;
        };
        let step = state.move_step;
        let selected = state.selected();
        if let Some(session) = selected.and_then(|guid| state.sessions.get_mut(&guid)) {
            session.key(key, step, Instant::now());
        }
    }
}

#[cfg(test)]
mod tests {
    use ip_editor::EditKey;
    use ip_overlay::{Key, KeyEvent, Modifiers};

    use super::meaning;

    #[test]
    fn a_key_acts_when_let_go_and_not_with_alt() {
        let event = |key, pressed, alt| KeyEvent {
            key,
            pressed,
            modifiers: Modifiers {
                alt,
                ..Modifiers::default()
            },
        };
        assert_eq!(
            meaning(event(Key::Delete, false, false)),
            Some(EditKey::Delete)
        );
        assert_eq!(meaning(event(Key::Left, false, false)), Some(EditKey::Left));
        assert_eq!(meaning(event(Key::Delete, true, false)), None);
        assert_eq!(meaning(event(Key::Up, false, true)), None);
        assert_eq!(meaning(event(Key::Other(0x41), false, false)), None);
    }
}
