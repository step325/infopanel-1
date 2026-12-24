//! The hand of a test on an overlay window, and what it waits to see.

#![allow(dead_code, clippy::unwrap_used, clippy::panic)]

use std::time::Instant;

use ip_frame::Frame;
use ip_model::{DisplayItem, Guid, Profile};
use ip_overlay::{Button, Key, KeyEvent, Modifiers, OverlayEvent, Point};
use ip_overlay::{PointerAction, PointerEvent, Response};
use ip_ui::{AppState, Backend};

use crate::windows_fake::{LIMIT, Seen, Window, demo, frame, until};

/// The centre of the star of the demo profile, whose corner is at 560,190.
pub const STAR: (i32, i32) = (590, 220);

pub const MIDDLE: PointerAction = PointerAction::Down(Button::Middle);
pub const LEFT: PointerAction = PointerAction::Down(Button::Left);
pub const LET_GO: PointerAction = PointerAction::Up(Button::Left);

pub fn held(action: PointerAction, at: (i32, i32), modifiers: Modifiers) -> OverlayEvent {
    let at = Point { x: at.0, y: at.1 };
    OverlayEvent::Pointer(PointerEvent {
        action,
        at,
        modifiers,
    })
}

pub fn mouse(action: PointerAction, at: (i32, i32)) -> OverlayEvent {
    held(action, at, Modifiers::default())
}

pub fn let_go(key: Key) -> OverlayEvent {
    OverlayEvent::Key(KeyEvent {
        key,
        pressed: false,
        modifiers: Modifiers::default(),
    })
}

/// The wheel button at a point.
pub fn choose(seen: &Seen, at: (i32, i32)) {
    seen.tell(mouse(MIDDLE, at));
    seen.tell(mouse(PointerAction::Up(Button::Middle), at));
}

/// A left drag of the selection, the whole of it.
pub fn drag(seen: &Seen, from: (i32, i32), to: (i32, i32), modifiers: Modifiers) {
    assert_eq!(seen.ask(mouse(LEFT, from)), Response::Consumed);
    seen.tell(held(PointerAction::Move, to, modifiers));
    seen.tell(mouse(LET_GO, to));
}

/// The names of the selected items of the demo profile.
pub fn selected(state: &AppState, profile: Guid) -> Vec<String> {
    let session = &state.sessions[&profile];
    let ids = session.selected_ids().into_iter();
    let named = ids.filter_map(|id| session.node(id)?.item().base());
    named.map(|base| base.name.clone()).collect()
}

/// The item of this name, at any depth, with the name of the group that holds it.
fn search(items: &[DisplayItem], name: &str, group: &str) -> Option<(DisplayItem, String)> {
    items.iter().find_map(|item| match item {
        _ if item.base().is_some_and(|base| base.name == name) => {
            Some((item.clone(), group.to_owned()))
        }
        DisplayItem::Group(inner) => search(&inner.items, name, &inner.base.name),
        _ => None,
    })
}

/// The position of an item and the group that holds it, "" at the top.
pub fn place(state: &AppState, profile: Guid, name: &str) -> Option<(i32, i32, String)> {
    let items = state.sessions[&profile].items();
    let (item, group) = search(&items, name, "")?;
    item.base().map(|base| (base.x, base.y, group))
}

/// Waits until the window of the demo profile can be edited: the session is there and
/// the drawing has said where the items are.
pub fn ready(window: &mut Window) -> Guid {
    let id = demo(window);
    until(window, "no session for the window", |state| {
        state.sessions.contains_key(&id)
    });
    let items = window.state().state().sessions[&id].items();
    let (star, _) = search(&items, "star", "").unwrap();
    let started = Instant::now();
    while window
        .state()
        .backend()
        .measure(&Profile::default(), &star)
        .is_none()
    {
        assert!(started.elapsed() < LIMIT, "not measured");
        frame(window);
    }
    id
}

/// Pixels of exactly this colour, as blue, green, red and alpha.
pub fn pixels(frame: &Frame, colour: [u8; 4]) -> usize {
    let (all, _) = frame.data().as_chunks::<4>();
    all.iter().filter(|&&pixel| pixel == colour).count()
}

/// Frames until the picture of the window is as `wanted`.
pub fn shown(window: &mut Window, seen: &Seen, what: &str, wanted: impl Fn(&Frame) -> bool) {
    let started = Instant::now();
    while !wanted(&seen.picture()) {
        assert!(started.elapsed() < LIMIT, "{what}");
        frame(window);
    }
}
