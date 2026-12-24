//! A place still waiting for its write when the list changes by another way. The
//! nearest tests are those of `saves.rs`, which have no room left for these.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;
mod windows_fake;

use std::fs;
use std::time::Duration;

use common::{OTHER, Scratch, add_profile, wiring};
use ip_model::{Guid, Listed};
use ip_store::{DataDir, Peeked, Store};
use ip_ui::{AppState, LIST_FILE, Warning};
use windows_fake::{Seen, Window, moved_to, play, until, wait, written};

/// Past the half second a place waits for.
const WRITTEN_BY_NOW: Duration = Duration::from_millis(1500);

/// The window of "Second", the last one opened, is dragged and the program has heard it.
fn dragged(window: &mut Window, seen: &Seen, window_x: i32) {
    let other: Guid = OTHER.parse().unwrap();
    seen.tell(moved_to(window_x, 88));
    until(window, "not moved", |state| {
        state.profile(&other).unwrap().window_x == window_x
    });
}

/// The position on the screen and the one in the file.
fn both(state: &AppState) -> (i32, i32) {
    let other: Guid = OTHER.parse().unwrap();
    let shown = state.profile(&other).unwrap().window_x;
    (shown, written(&state.store, other).window_x)
}

/// "Save" and "Revert" within the half second are the later word on the place.
#[test]
fn a_place_not_written_yet_leaves_the_list_as_the_user_then_set_it() {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    add_profile(&scratch.path().join("data"), "Second", "");
    let other: Guid = OTHER.parse().unwrap();
    play(&wiring, |window, seen| {
        seen.opened();
        seen.opened();
        dragged(window, seen, 777);
        let state = window.state_mut().state_mut();
        let mut profile = state.profile(&other).unwrap().clone();
        profile.window_x = 5;
        state.apply_profile(profile);
        state.save_profile(other).unwrap();
        wait(window, WRITTEN_BY_NOW);
        assert_eq!(both(window.state().state()), (5, 5), "after Save");
        dragged(window, seen, 444);
        let state = window.state_mut().state_mut();
        assert!(state.revert_profile(other).unwrap());
        wait(window, WRITTEN_BY_NOW);
        assert_eq!(both(window.state().state()), (5, 5), "after Revert");
    });
    let store = Store::new(DataDir::new(scratch.path().join("data")));
    assert_eq!(written(&store, other).window_x, 5);
}

/// With nothing left to read the place into, the list the program holds is written.
#[test]
fn a_list_damaged_or_gone_while_running_is_written_again_when_a_window_moves() {
    for gone in [false, true] {
        lost_and_written_again(gone);
    }
}

fn lost_and_written_again(gone: bool) {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    let data = scratch.path().join("data");
    add_profile(&data, "Second", "");
    let other: Guid = OTHER.parse().unwrap();
    play(&wiring, |window, seen| {
        seen.opened();
        seen.opened();
        let list = data.join("profiles.xml");
        drop(fs::remove_file(data.join("profiles.xml.bak")));
        if gone {
            fs::remove_file(&list).unwrap();
        } else {
            fs::write(&list, b"<broken").unwrap();
        }
        dragged(window, seen, 77);
        until(window, "the list is not written", |state| {
            matches!(state.store.peek_profiles(), Ok(Peeked::Read(_)))
        });
        let state = window.state().state();
        let Ok(Peeked::Read(found)) = state.store.peek_profiles() else {
            panic!("no list of profiles");
        };
        let known = found.profiles.iter().filter_map(Listed::known);
        assert_eq!(known.count(), 2, "gone: {gone}");
        assert_eq!(written(&state.store, other).window_x, 77);
        let told = state
            .pending_warnings()
            .iter()
            .any(|warning| matches!(warning, Warning::Damaged { file, .. } if file == LIST_FILE));
        assert_eq!(told, !gone);
    });
}

/// With the backup still good the list is restored from it, and the place goes into
/// that one: what nobody confirmed is not written.
#[test]
fn a_list_restored_from_its_backup_takes_the_place_and_nothing_unconfirmed() {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    let data = scratch.path().join("data");
    add_profile(&data, "Second", "");
    let other: Guid = OTHER.parse().unwrap();
    play(&wiring, |window, seen| {
        seen.opened();
        seen.opened();
        let list = data.join("profiles.xml");
        fs::copy(&list, data.join("profiles.xml.bak")).unwrap();
        let state = window.state_mut().state_mut();
        let mut profile = state.profile(&other).unwrap().clone();
        profile.name = "NOT CONFIRMED".to_owned();
        state.apply_profile(profile);
        fs::write(&list, b"<broken").unwrap();
        dragged(window, seen, 77);
        until(window, "the list is not written", |state| {
            matches!(state.store.peek_profiles(), Ok(Peeked::Read(_)))
        });
        let found = written(&window.state().state().store, other);
        assert_eq!((found.name.as_str(), found.window_x), ("Second", 77));
    });
}
