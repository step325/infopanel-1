//! The editing on the overlay windows (01-22, 01-44..01-47): the mouse and the keyboard
//! of a window reach the one editing session of the profile. The nearest tests are those
//! of `interface.rs`, where the windows are only watched.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;
mod overlay;
mod windows_fake;

use std::fs;

use common::{DEMO, Scratch, add_profile, wiring};
use ip_overlay::{Key, Modifiers, PointerAction, Response};
use overlay::*;
use windows_fake::{demo, frame, play, until};

/// 01-44, 01-45, 03-24: the wheel button chooses, the left one drags the selection and
/// keeps the window still; the step is one, shared with the page.
#[test]
fn the_wheel_button_chooses_and_the_left_one_drags_the_item() {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    let file = scratch.path().join(format!("data/profiles/{DEMO}.xml"));
    let written = fs::read(&file).unwrap();
    play(&wiring, |window, seen| {
        seen.opened();
        let id = ready(window);
        // Nothing is selected: the left button moves the window and chooses nothing.
        assert_eq!(seen.ask(mouse(LEFT, STAR)), Response::Pass);
        seen.tell(mouse(LET_GO, STAR));
        choose(seen, STAR);
        until(window, "not chosen", |state| {
            selected(state, id) == ["star"]
        });
        assert_eq!(seen.ask(mouse(LEFT, (10, 355))), Response::Pass);
        until(window, "not cleared", |state| {
            selected(state, id).is_empty()
        });
        choose(seen, STAR);
        until(window, "not chosen", |state| {
            selected(state, id) == ["star"]
        });
        // 10-36: the left Ctrl or Shift adds, the right ones do not.
        let load = (330, 206);
        let ctrl = |left| Modifiers {
            left_ctrl: left,
            right_ctrl: !left,
            ..Modifiers::default()
        };
        seen.tell(held(MIDDLE, load, ctrl(true)));
        until(window, "not added", |state| {
            selected(state, id) == ["load", "star"]
        });
        seen.tell(held(MIDDLE, load, ctrl(false)));
        until(window, "not alone", |state| selected(state, id) == ["load"]);
        choose(seen, STAR);
        until(window, "not chosen", |state| {
            selected(state, id) == ["star"]
        });
        // The grip follows the selection from the round that saw it.
        frame(window);
        drag(seen, STAR, (622, 239), Modifiers::default());
        // 592 and 209 go to the nearest step of 5.
        until(window, "not dragged", |state| {
            place(state, id, "star") == Some((590, 210, String::new()))
        });
        let state = window.state_mut().state_mut();
        state.settings.editor.autosave_enabled = true;
        state.settings.editor.autosave_idle_seconds = 1;
        until(window, "no automatic copy", |state| {
            state.store.dir().autosave_items(&id).is_file()
        });
        let state = window.state_mut().state_mut();
        let session = state.sessions.get_mut(&id).unwrap();
        assert!(session.is_dirty() && session.undo(), "one step, shared");
        assert_eq!(place(state, id, "star"), Some((560, 190, String::new())));
    });
    // Nobody pressed "Save".
    assert_eq!(fs::read(&file).unwrap(), written);
}

/// 01-22, 01-45, 01-46: Shift keeps one axis, a guide attracts, the arrows move by the
/// step of the page when let go and Delete removes.
#[test]
fn shift_guides_arrows_and_delete_act_as_on_the_page() {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    play(&wiring, |window, seen| {
        seen.opened();
        let id = ready(window);
        choose(seen, STAR);
        until(window, "not chosen", |state| {
            selected(state, id) == ["star"]
        });
        frame(window);
        let shift = Modifiers {
            right_shift: true,
            ..Modifiers::default()
        };
        drag(seen, STAR, (620, 228), shift);
        until(window, "not along the axis", |state| {
            place(state, id, "star") == Some((590, 190, String::new()))
        });
        frame(window);
        // 221 is 220 on the step and 222 on the vertical guide.
        drag(seen, (620, 220), (251, 220), Modifiers::default());
        until(window, "not on the guide", |state| {
            place(state, id, "star") == Some((222, 190, String::new()))
        });
        window.state_mut().state_mut().move_step = window.state().state().move_step.next();
        let mut pressed = let_go(Key::Right);
        if let ip_overlay::OverlayEvent::Key(event) = &mut pressed {
            event.pressed = true;
        }
        seen.tell(pressed);
        seen.tell(let_go(Key::Right));
        seen.tell(let_go(Key::Down));
        until(window, "not moved", |state| {
            place(state, id, "star") == Some((232, 200, String::new()))
        });
        // Alt+F4 in the middle of a drag ends it: what follows is a step of its own.
        frame(window);
        assert_eq!(seen.ask(mouse(LEFT, (240, 220))), Response::Consumed);
        seen.tell(mouse(PointerAction::Move, (340, 220)));
        seen.tell(ip_overlay::OverlayEvent::Closed);
        until(window, "not dragged", |state| {
            place(state, id, "star") == Some((330, 200, String::new()))
        });
        frame(window);
        seen.tell(let_go(Key::Left));
        until(window, "not moved", |state| {
            place(state, id, "star") == Some((320, 200, String::new()))
        });
        let state = window.state_mut().state_mut();
        assert!(state.sessions.get_mut(&id).unwrap().undo());
        assert_eq!(place(state, id, "star"), Some((330, 200, String::new())));
        seen.tell(let_go(Key::Delete));
        until(window, "not deleted", |state| {
            place(state, id, "star").is_none()
        });
    });
}

/// The window of a profile that is not the one being edited chooses nothing; a left
/// press on it clears the selection, as in the original.
#[test]
fn only_the_window_of_the_edited_profile_chooses_and_drags() {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    add_profile(&scratch.path().join("data"), "Second", "");
    play(&wiring, |window, seen| {
        assert_eq!(seen.opened().0, DEMO);
        seen.opened();
        let id = demo(window);
        until(window, "no session", |state| {
            state.sessions.contains_key(&id)
        });
        let state = window.state_mut().state_mut();
        let session = state.sessions.get_mut(&id).unwrap();
        let first = session.nodes()[0].id();
        session.select(first);
        frame(window);
        choose(seen, (5, 5));
        frame(window);
        frame(window);
        assert_eq!(selected(window.state().state(), id), ["backdrop"]);
        assert_eq!(seen.ask(mouse(LEFT, (5, 5))), Response::Pass);
        until(window, "not cleared", |state| {
            selected(state, id).is_empty()
        });
        assert_eq!(window.state().state().sessions.len(), 1);
    });
}
