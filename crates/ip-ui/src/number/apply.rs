//! When a draft reaches the model. It is applied from outside the drawing of its field:
//! before a frame is drawn, so that a press that removes the field (a menu, a button)
//! finds the value already there, and after it, for Enter, Tab, the steps and the fields
//! that follow the typing.

use std::time::Instant;

use eframe::egui::{Context, Event, Key, Rect};
use ip_editor::ItemId;
use ip_model::{DisplayItem, Guid, Profile, Settings};
use ip_plugins::{ConfigType, ConfigValue};

use super::draft::{Draft, SettingRef, Target, put, take};
use crate::text::media;
use crate::{AppState, Change, Notice, Page, refusal};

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

fn commit_item(state: &mut AppState, at: (Guid, ItemId), edit: impl FnOnce(&mut DisplayItem)) {
    let (guid, id) = at;
    let session = state.sessions.get_mut(&guid);
    // Told here: the Design page may be gone before it looks again.
    if session.is_some_and(|session| session.update_item(id, Instant::now(), edit)) {
        state.record(Change::Items(guid));
    }
}

fn commit_settings(state: &mut AppState, edit: impl FnOnce(&mut Settings)) {
    let before = state.settings.clone();
    edit(&mut state.settings);
    if state.settings != before {
        state.record(Change::Settings);
    }
}

/// A text goes as it is; a number as the type of its setting.
fn commit_setting(state: &mut AppState, at: &SettingRef, draft: &Draft) {
    let value = match at.kind {
        ConfigType::Integer => match draft.rule.accept(&draft.text) {
            // Inside the limits of an `int`: the rule saw to it.
            Some(number) => ConfigValue::Integer(number as i32),
            None => return,
        },
        ConfigType::Double => match draft.rule.accept(&draft.text) {
            Some(number) => ConfigValue::Double(number),
            None => return,
        },
        _ => ConfigValue::Text(draft.text.clone()),
    };
    let at = (at.key.as_str(), at.plugin_id.as_str(), at.property.as_str());
    state.change_setting(at, value);
}

fn commit(state: &mut AppState, draft: &Draft) {
    if let Target::Setting(at) = &draft.target {
        commit_setting(state, at, draft);
        return;
    }
    if let Target::Line(guid, id, set) = draft.target {
        // An address that is a path of the network is not taken: the user is told why.
        if let Some(refusal) = refusal::address(&draft.text) {
            state.notify(Notice::error(media::REFUSED_TITLE, refusal.reason()));
        }
        commit_item(state, (guid, id), |item| set(item, &draft.text));
        return;
    }
    if let Target::SettingsLine(set) = draft.target {
        commit_settings(state, |settings| set(settings, &draft.text));
        return;
    }
    let Some(value) = draft.rule.accept(&draft.text) else {
        return;
    };
    match draft.target.clone() {
        Target::Profile(guid, set) => commit_profile(state, guid, set, value),
        Target::Item(guid, id, set) => commit_item(state, (guid, id), |item| set(item, value)),
        // Taken above.
        Target::Line(..) | Target::SettingsLine(_) | Target::Setting(_) => {}
        Target::Settings(set) => commit_settings(state, |settings| set(settings, value)),
    }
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
        // A field no longer drawn has no focus either: egui takes it (`Focus::end_pass`).
        moved || !focused || pressed_outside(ctx, draft.rect)
    });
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
