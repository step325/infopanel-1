//! What is typed and not yet in the model. A draft is applied from outside the drawing of
//! its field: before a frame is drawn, so that a press that removes the field (a menu, a
//! button) finds the value already there, and after it, for Enter, Tab and the arrows.

use std::time::Instant;

use eframe::egui::{Context, Event, Id, Key, Rect, Response, Ui};
use ip_editor::ItemId;
use ip_model::{DisplayItem, Guid, Profile, Settings};

use super::Rule;
use crate::{AppState, Change, Page};

/// Where the value of a field goes.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Target {
    Profile(Guid, fn(&mut Profile, f64)),
    Item(Guid, ItemId, fn(&mut DisplayItem, f64)),
    Settings(fn(&mut Settings, f64)),
}

#[derive(Clone)]
struct Draft {
    id: Id,
    text: String,
    /// What the field showed before being typed in: the same text changes nothing.
    shown: String,
    rect: Rect,
    rule: Rule,
    target: Target,
    /// The field was on the screen in the last frame.
    drawn: bool,
    /// An arrow was pressed: to be applied at once.
    stepped: bool,
}

fn key() -> Id {
    Id::unique("number drafts")
}

fn take(ctx: &Context) -> Vec<Draft> {
    ctx.data_mut(|data| data.remove_temp(key()))
        .unwrap_or_default()
}

fn put(ctx: &Context, drafts: Vec<Draft>) {
    ctx.data_mut(|data| data.insert_temp(key(), drafts));
}

/// The text waiting in a field.
pub(super) fn held(ctx: &Context, id: Id) -> Option<String> {
    let drafts: Vec<Draft> = ctx.data(|data| data.get_temp(key()))?;
    let found = drafts.into_iter().find(|draft| draft.id == id);
    found.map(|draft| draft.text)
}

/// Remembers the text of a field drawn in this frame.
pub(super) fn keep(
    ui: &Ui,
    field: &Response,
    text: String,
    shown: String,
    (rule, target): (Rule, Target),
    stepped: bool,
) {
    let mut drafts = take(ui.ctx());
    let before = drafts.iter().position(|draft| draft.id == field.id);
    let shown = before.map_or(shown, |at| drafts.remove(at).shown);
    drafts.push(Draft {
        id: field.id,
        text,
        shown,
        rect: field.rect,
        rule,
        target,
        drawn: true,
        stepped,
    });
    put(ui.ctx(), drafts);
}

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
    if draft.text == draft.shown {
        return;
    }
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

/// Applies the drafts `done` says are over; the others wait.
fn apply(ctx: &Context, state: &mut AppState, done: impl Fn(&Draft) -> bool) {
    let mut drafts = take(ctx);
    // Escape gives up what was typed.
    if ctx.input(|input| input.key_pressed(Key::Escape)) {
        return;
    }
    drafts.retain_mut(|draft| {
        if !done(draft) {
            return true;
        }
        commit(state, draft);
        // A stepped field keeps the keyboard, for the next step.
        if !draft.stepped {
            ctx.memory_mut(|memory| memory.surrender_focus(draft.id));
        }
        false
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
    for draft in take(ctx) {
        commit(state, &draft);
    }
}
