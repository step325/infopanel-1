//! Files found damaged while the program runs are told to the user, not to the log
//! alone. The nearest tests are those of `startup.rs`, which read the same files with
//! no interface to tell.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;
mod windows_fake;

use std::fs;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};

use common::{DEMO, OTHER, Scratch, add_profile, files, wiring};
use egui_kittest::kittest::Queryable;
use ip_ui::{LIST_FILE, Page, SETTINGS_FILE, Warning};
use windows_fake::{frame, play, until};

/// One program at a time: under Wine, "Profile 1" reading the fonts while the program
/// of another test draws text crashes inside DirectWrite (observed; never one at a
/// time). A real program is alone in its process.
fn alone() -> MutexGuard<'static, ()> {
    static ALONE: Mutex<()> = Mutex::new(());
    ALONE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The files of the data folder that were set aside.
fn set_aside(data: &Path) -> usize {
    let found = files(data).into_iter();
    let aside = |path: &Path| path.to_string_lossy().contains(".corrupt-");
    found
        .filter(|(path, _)| aside(path) && !path.starts_with(data.join("trash")))
        .count()
}

/// Without the list the user sees "Profile 1" alone and has to be told why, and only
/// the dialog of the damaged list lets the cleanup work again.
#[test]
fn damaged_settings_and_list_of_profiles_are_told_and_the_copy_can_be_dismissed() {
    let _alone = alone();
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    let data = scratch.path().join("data");
    fs::write(data.join("settings.xml"), b"<broken").unwrap();
    fs::write(data.join("profiles.xml"), b"<broken").unwrap();
    play(&wiring, |window, _| {
        let warnings = window.state().state().pending_warnings().to_vec();
        let [
            Warning::Damaged { file: first, .. },
            Warning::Damaged { file: second, .. },
            Warning::DamagedList(copy),
        ] = warnings.as_slice()
        else {
            panic!("{warnings:?}");
        };
        assert_eq!(
            (first.as_str(), second.as_str()),
            (SETTINGS_FILE, LIST_FILE)
        );
        assert!(copy.is_file());
        for button in ["OK", "OK", "Dismiss it"] {
            window.run_steps(2);
            window.get_by_label(button).click();
            frame(window);
        }
        until(window, "still warned", |state| {
            state.pending_warnings().is_empty()
        });
    });
    // The copy of the list went to the trash; that of the settings stays.
    assert_eq!(set_aside(&data), 1);
}

#[test]
fn a_list_of_profiles_read_from_its_backup_is_told() {
    let _alone = alone();
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    let list = scratch.path().join("data/profiles.xml");
    fs::copy(&list, list.with_extension("xml.bak")).unwrap();
    fs::write(&list, b"<broken").unwrap();
    play(&wiring, |window, _| {
        let warnings = window.state().state().pending_warnings();
        assert!(
            matches!(
                warnings,
                [Warning::Restored { file, damaged: Some(_) }, Warning::DamagedList(_)]
                    if file == LIST_FILE
            ),
            "{warnings:?}"
        );
    });
}

/// The drawing reads the elements before any session does, and is then the one that
/// puts a backup in their place: at the start, and when a profile is switched on from
/// its card, where its preview has already read the same file without touching it.
#[test]
fn elements_read_from_their_backup_for_a_window_are_told() {
    let _alone = alone();
    for kept in [true, false] {
        switched_on_after_its_preview(kept);
    }
}

/// "Demo" is on at the start and has a backup; "Second" is off, and has one if `kept`.
fn switched_on_after_its_preview(kept: bool) {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    let data = scratch.path().join("data");
    add_profile(&data, "Second", "");
    let list = data.join("profiles.xml");
    let text = fs::read_to_string(&list).unwrap();
    let on = "<Active>true</Active></Profile></ArrayOfProfile>";
    let off = "<Active>false</Active></Profile></ArrayOfProfile>";
    assert!(text.contains(on));
    fs::write(&list, text.replace(on, off)).unwrap();
    let items = |guid: &str| data.join(format!("profiles/{guid}.xml"));
    let backup = |guid: &str| items(DEMO).with_file_name(format!("{guid}.xml.bak"));
    fs::copy(items(DEMO), backup(DEMO)).unwrap();
    if kept {
        fs::copy(items(DEMO), backup(OTHER)).unwrap();
    }
    for guid in [OTHER, DEMO] {
        fs::write(items(guid), b"<broken").unwrap();
    }
    play(&wiring, |window, seen| {
        seen.opened();
        frame(window);
        let warnings = window.state().state().pending_warnings();
        assert!(
            matches!(warnings, [Warning::Restored { file, .. }]
                if file == "\"Demo\" display items"),
            "{warnings:?}"
        );
        let other = OTHER.parse().unwrap();
        window.state_mut().state_mut().go_to(Page::Profiles);
        until(window, "no preview", |state| {
            state.previews.contains_key(&other)
        });
        let state = window.state_mut().state_mut();
        state.set_profile_active(other, true).unwrap();
        until(window, "not told", |state| {
            state.pending_warnings().len() == 2
        });
        let warnings = window.state().state().pending_warnings();
        let file = match &warnings[1] {
            Warning::Restored { file, .. } if kept => file,
            Warning::Damaged { file, .. } if !kept => file,
            other => panic!("kept: {kept}, {other:?}"),
        };
        assert_eq!(file, "\"Second\" display items");
    });
    assert_eq!(set_aside(&data), 2, "kept: {kept}");
}
