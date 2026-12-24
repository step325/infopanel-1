//! When a draft reaches the model. It is applied from outside the drawing of its field:
//! before a frame is drawn, so that a press that removes the field (a menu, a button)
//! finds the value already there, and after it, for Enter, Tab, the steps and the fields
//! that follow the typing.

use std::time::Instant;

use eframe::egui::{Context, Event, Key, Rect};
use ip_model::{DisplayItem, Guid, Profile};

use super::draft::{Draft, Target, put, take};
use crate::{AppState, Change, Page};

fn commit_profile(state: &mut AppState, guid: Guid, set: fn(&mut Profile, f64), value: f64) {
    let Some(before) = state.profile(&guid) else {
        return;
    };
    let mut profile = before.clone();
    set(&mut profile, value);
    if profile != *before {
        state.apply_profile(profile);
    }
}

fn commit(state: &mut AppState, draft: &Draft) {
    let Some(value) = draft.rule.accept(&draft.text) else {
        return;
    };
    match draft.target {
        Target::Profile(guid, set) => commit_profile(state, guid, set, value),
        Target::Item(guid, id, set) => {
            let session = state.sessions.get_mut(&guid);
            let edit = |item: &mut DisplayItem| set(item, value);
            // Told here: the Design page may be gone before it looks again.
            if session.is_some_and(|session| session.update_item(id, Instant::now(), edit)) {
                state.record(Change::Items(guid));
            }
        }
        Target::Settings(set) => {
            let before = state.settings.clone();
            set(&mut state.settings, value);
            if state.settings != before {
                state.record(Change::Settings);
            }
        }
    }
}

/// Forgets that the fields were drawn: the next frame says it again.
fn new_frame(ctx: &Context) {
    let mut drafts = take(ctx);
    drafts.iter_mut().for_each(|draft| draft.drawn = false);
    put(ctx, drafts);
}

/// Applies the drafts `done` says are over; the others wait, those of the fields that
/// follow the typing already written.
fn apply(ctx: &Context, state: &mut AppState, done: impl Fn(&Draft) -> bool) {
    let mut drafts = take(ctx);
    // Escape gives up what was typed.
    if ctx.input(|input| input.key_pressed(Key::Escape)) {
        return;
    }
    drafts.retain_mut(|draft| {
        let over = done(draft);
        if draft.unwritten && (over || draft.rule.live) {
            commit(state, draft);
            draft.unwritten = false;
        }
        // A stepped field keeps the keyboard, for the next step.
        if over && !draft.stepped {
            ctx.memory_mut(|memory| memory.surrender_focus(draft.id));
        }
        !over
    });
    put(ctx, drafts);
}

fn pressed_outside(ctx: &Context, rect: Rect) -> bool {
    ctx.input(|input| {
        input.events.iter().any(|event| {
            matches!(event, Event::PointerButton { pos, pressed: true, .. }
                if !rect.contains(*pos))
        })
    })
}

/// To be called before anything is drawn. `shown` is the page and the profile of the
/// last frame: a field does not outlive either.
pub(crate) fn before_drawing(ctx: &Context, state: &mut AppState, shown: (Page, Option<Guid>)) {
    let moved = shown != (state.page(), state.selected());
    apply(ctx, state, |draft| {
        let focused = ctx.memory(|memory| memory.has_focus(draft.id));
        moved || !draft.drawn || !focused || pressed_outside(ctx, draft.rect)
    });
    new_frame(ctx);
}

/// To be called when everything is drawn: a box left with Enter or Tab, or stepped.
pub(crate) fn after_drawing(ctx: &Context, state: &mut AppState) {
    apply(ctx, state, |draft| {
        let focused = ctx.memory(|memory| memory.has_focus(draft.id));
        draft.stepped || !focused
    });
}

/// Applies every draft: the window is minimized or the program closes.
pub(crate) fn commit_all(ctx: &Context, state: &mut AppState) {
    for draft in take(ctx).into_iter().filter(|draft| draft.unwritten) {
        commit(state, &draft);
    }
}
