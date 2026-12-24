//! What of the list of profiles is written when the program saves by itself: what the
//! pages have not confirmed stays out of the file. The nearest tests are those of
//! `interface.rs`, which watch the windows and the settings.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;
mod windows_fake;

use std::fs;

use common::{OTHER, Scratch, add_profile, wiring};
use ip_model::{DisplayItem, DisplayItems, Guid, Listed, Profile, SensorItem};
use ip_overlay::{OverlayEvent, Placed};
use ip_store::{DataDir, Peeked, Store};
use ip_ui::AppState;
use windows_fake::{demo, play, until};

/// A profile as `profiles.xml` holds it now.
fn written(store: &Store, guid: Guid) -> Profile {
    let Peeked::Read(list) = store.peek_profiles().unwrap() else {
        panic!("no list of profiles");
    };
    let mut known = list.profiles.iter().filter_map(Listed::known);
    known.find(|p| p.guid == guid).unwrap().clone()
}

/// A change on the properties of a profile that nobody has confirmed with "Save".
fn typed(state: &mut AppState, guid: Guid, name: &str) {
    let mut profile = state.profile(&guid).unwrap().clone();
    name.clone_into(&mut profile.name);
    state.apply_profile(profile);
}

fn moved_to(window_x: i32, window_y: i32) -> OverlayEvent {
    OverlayEvent::Moved(Placed {
        target_window: None,
        window_x,
        window_y,
    })
}

/// CFG-29: a window the user moves or resizes writes its place into the list as last
/// saved, and "Revert" still undoes the rest. The original writes nothing then
/// (`DisplayWindow.xaml.cs`, `Window_MouseDown`).
#[test]
fn moving_a_window_writes_its_place_and_nothing_else_of_the_list() {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    add_profile(&scratch.path().join("data"), "Second", "");
    let other: Guid = OTHER.parse().unwrap();
    let mut first = Guid::from_bytes([0; 16]);
    play(&wiring, |window, seen| {
        // The window of "Second" comes last: it is the one that speaks.
        seen.opened();
        seen.opened();
        let id = demo(window);
        first = id;
        let state = window.state_mut().state_mut();
        typed(state, id, "NOT CONFIRMED");
        typed(state, other, "HALF TYPED");
        seen.tell(moved_to(77, 88));
        until(window, "the place is not written", |state| {
            written(&state.store, other).window_x == 77
        });
        seen.tell(OverlayEvent::Resized {
            width: 300,
            height: 150,
        });
        until(window, "the size is not written", |state| {
            written(&state.store, other).width == 300
        });
        let state = window.state().state();
        assert_eq!(written(&state.store, id).name, "Demo");
        let file = written(&state.store, other);
        assert_eq!((file.name.as_str(), file.window_y), ("Second", 88));
        // What is on the screen stays as the user left it.
        assert_eq!(state.profile(&id).unwrap().name, "NOT CONFIRMED");
        let state = window.state_mut().state_mut();
        assert!(state.revert_profile(id).unwrap());
        assert_eq!(state.profile(&id).unwrap().name, "Demo");
        // Ending before the half second writes the place all the same.
        typed(state, id, "NOT CONFIRMED");
        seen.tell(moved_to(99, 88));
        until(window, "not moved", |state| {
            state.profile(&other).unwrap().window_x == 99
        });
    });
    let store = Store::new(DataDir::new(scratch.path().join("data")));
    assert_eq!(written(&store, first).name, "Demo");
    let file = written(&store, other);
    assert_eq!((file.name.as_str(), file.window_x), ("Second", 99));
}

/// CFG-50, 01-40, 04-30: the sensors of an imported profile are found again by name,
/// and its elements alone are written, with or without a session open on it.
#[test]
fn the_sensors_of_an_imported_profile_are_bound_to_those_of_this_computer() {
    for open in [false, true] {
        bound_after_the_import(open);
    }
}

fn bound_after_the_import(open: bool) {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    let out = scratch.path().join("out");
    fs::create_dir_all(&out).unwrap();
    play(&wiring, |window, _| {
        until(window, "no readings", |state| {
            !state.sensors.hwinfo.is_empty()
        });
        let row = window.state().state().sensors.hwinfo[0].clone();
        let id = demo(window);
        let state = window.state_mut().state_mut();
        let elsewhere = state.create_profile("Arial").unwrap();
        let mut item = SensorItem::default();
        item.binding.sensor_name.clone_from(&row.name);
        (item.binding.id, item.binding.entry_id) = (100, 5);
        let list = DisplayItems {
            items: vec![DisplayItem::Sensor(item)],
            ..DisplayItems::default()
        };
        state.store.save_items(&elsewhere, &list).unwrap();
        let archive = state.export_profile(elsewhere, &out).unwrap();
        let imported = state.import_profile(&archive).unwrap();
        // The import selects what it brought: with another profile selected, no
        // session is opened on it.
        if open {
            state.open_for_overlay(imported).unwrap();
        } else {
            state.select(id);
        }
        typed(state, id, "NOT CONFIRMED");
        until(window, "not bound", |state| {
            let list = state.store.load_items(&imported).unwrap().value().unwrap();
            let DisplayItem::Sensor(found) = &list.items[0] else {
                return false;
            };
            let binding = &found.binding;
            (binding.id, binding.instance, binding.entry_id) == (row.id, row.instance, row.entry)
        });
        let state = window.state().state();
        assert_eq!(written(&state.store, id).name, "Demo", "open: {open}");
        match state.sessions.get(&imported) {
            Some(session) => assert!(open && !session.is_dirty()),
            None => assert!(!open),
        }
    });
}
