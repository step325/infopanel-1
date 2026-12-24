//! What the editing puts on an overlay window: the group a drag would enter, the grid and
//! the boxes of the selection (01-47, 03-02..03-04, 03-07, CFG-13). The gestures are in
//! `overlay_edit.rs`.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;
mod overlay;
mod windows_fake;

use common::{Scratch, wiring};
use ip_overlay::{PointerAction, Response};
use overlay::*;
use windows_fake::{frame, play, until};

/// 01-47, 03-04: a drag over a group marks it and, let go there, puts the item in it.
#[test]
fn a_drag_enters_a_group_and_leaves_it_again() {
    const ORANGE: [u8; 4] = [0, 165, 255, 255];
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
        assert_eq!(seen.ask(mouse(LEFT, STAR)), Response::Consumed);
        seen.tell(mouse(PointerAction::Move, (175, 294)));
        shown(window, seen, "no group marked", |picture| {
            pixels(picture, ORANGE) > 20
        });
        seen.tell(mouse(LET_GO, (175, 294)));
        until(window, "not in the group", |state| {
            place(state, id, "star").is_some_and(|(.., group)| group == "cluster")
        });
        shown(window, seen, "still marked", |picture| {
            pixels(picture, ORANGE) == 0
        });
        // The window lost the mouse: the drag ends there, out of the group.
        assert_eq!(seen.ask(mouse(LEFT, (175, 294))), Response::Consumed);
        seen.tell(mouse(PointerAction::Move, (590, 100)));
        seen.tell(mouse(PointerAction::Lost, (590, 100)));
        until(window, "still in the group", |state| {
            place(state, id, "star").is_some_and(|(.., group)| group.is_empty())
        });
    });
}

/// 03-02, 03-03, 03-07, CFG-13: the grid and the blinking boxes are on the window while
/// something is selected, and not on the canvas.
#[test]
fn the_grid_and_the_boxes_are_on_the_window_and_not_on_the_canvas() {
    const GRID: [u8; 4] = [1, 254, 253, 255];
    const BOX: [u8; 4] = [2, 252, 3, 255];
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    play(&wiring, |window, seen| {
        seen.opened();
        let id = ready(window);
        let state = window.state_mut().state_mut();
        state.settings.editor.grid_lines_color = "#FFFDFE01".to_owned();
        state.settings.editor.selected_item_color = "#FF03FC02".to_owned();
        frame(window);
        assert_eq!(pixels(&seen.picture(), GRID), 0, "nothing is selected");
        choose(seen, STAR);
        shown(window, seen, "no grid", |picture| {
            pixels(picture, GRID) > 500
        });
        shown(window, seen, "no box", |picture| pixels(picture, BOX) > 50);
        shown(window, seen, "no blink", |picture| {
            pixels(picture, BOX) == 0
        });
        let state = window.state_mut().state_mut();
        state.settings.editor.show_grid_lines = false;
        shown(window, seen, "grid left", |picture| {
            pixels(picture, GRID) == 0
        });
        let state = window.state_mut().state_mut();
        state.settings.editor.show_grid_lines = true;
        state.go_to(ip_ui::Page::Design);
        until(window, "no canvas", |state| state.canvas.contains_key(&id));
        shown(window, seen, "no grid", |picture| {
            pixels(picture, GRID) > 500
        });
        let canvas = &window.state().state().canvas[&id];
        assert_eq!(pixels(canvas, GRID) + pixels(canvas, BOX), 0);
    });
}
