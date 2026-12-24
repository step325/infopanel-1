//! A computer without `ffmpeg`: the videos show their placeholder and the program says
//! why once. The nearest tests are those of `ip-render` on a video that cannot be
//! played, which have no program around them.
//!
//! The `PATH` is emptied in a child of the test, where `ffmpeg` is looked for elsewhere
//! than on Windows; on Windows it is looked for beside the program alone.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;
mod windows_fake;

use std::env;
use std::fs;
use std::process::Command;

use common::{OTHER, Scratch, add_profile, logged, wiring};
use egui_kittest::kittest::Queryable;
use ip_model::{DisplayItem, DisplayItems, ImageItem};
use ip_store::{DataDir, Store};
use ip_ui::Page;
use windows_fake::{alone, play, until};

const CHILD: &str = "IP_APP_VIDEOS_CHILD";
const HERE: &str = "without_ffmpeg_the_program_says_so_once";
const WHY: &str = "FFmpeg was not found";

/// A second profile with two videos of its own.
fn films(scratch: &Scratch) {
    let data = scratch.path().join("data");
    add_profile(&data, "Films", "");
    let mut list = DisplayItems::default();
    for name in ["sea.mp4", "sky.mp4"] {
        let file = scratch.path().join(name);
        fs::write(&file, b"not a video").unwrap();
        let mut item = ImageItem::default();
        item.base.name = name.to_owned();
        item.image.file_path = Some(file.display().to_string());
        list.items.push(DisplayItem::Image(item));
    }
    let store = Store::new(DataDir::new(data));
    store.save_items(&OTHER.parse().unwrap(), &list).unwrap();
}

fn run_without_ffmpeg() {
    let _turn = alone();
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    films(&scratch);
    play(&wiring, |window, _| {
        // The previews of the cards draw every profile.
        window.state_mut().state_mut().go_to(Page::Profiles);
        until(window, "not found out", |state| {
            state.videos_unavailable.is_some()
        });
        // A few frames alone: the harness counts a quarter of a second for each, and a
        // notice leaves after ten.
        window.run_steps(3);
        let shown = window.query_all_by_label_contains(WHY);
        assert_eq!(shown.count(), 1, "one notice");
    });
    let log = logged(&scratch.path().join("data/logs"));
    assert_eq!(log.matches(WHY).count(), 1, "{log}");
}

#[test]
fn without_ffmpeg_the_program_says_so_once() {
    if env::var_os(CHILD).is_some() {
        return run_without_ffmpeg();
    }
    let child = Command::new(env::current_exe().unwrap())
        .args(["--exact", HERE, "--nocapture"])
        .env("PATH", "")
        .env(CHILD, "1")
        .status()
        .unwrap();
    assert!(child.success());
}
