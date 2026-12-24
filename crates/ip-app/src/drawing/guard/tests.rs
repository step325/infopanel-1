#![allow(clippy::panic, clippy::unwrap_used)]

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use ip_model::{DisplayItem, Guid, Profile, TargetWindow};

use super::{IN_A_ROW, IN_ALL, Outcome, Panics, SameDrawing};
use crate::crash::on_panic;
use crate::logging::Log;
use crate::scenes::Scene;

impl SameDrawing for u8 {
    fn same_drawing(&self, other: &Self) -> bool {
        self == other
    }
}

const PROFILE: Guid = Guid::from_bytes([1; 16]);

fn at(seconds: u64) -> Duration {
    Duration::from_secs(seconds)
}

fn fail<T: SameDrawing>(panics: &mut Panics<T>, scene: &Arc<T>, now: Duration) -> Outcome {
    panics.guard(PROFILE, scene, now, || panic!("boom"))
}

/// Whether the profile is still drawn.
fn drawn<T: SameDrawing>(panics: &mut Panics<T>, scene: &Arc<T>, now: Duration) -> bool {
    let mut drawn = false;
    panics.guard(PROFILE, scene, now, || drawn = true);
    drawn
}

#[test]
fn after_a_few_panics_in_a_row_the_profile_is_no_longer_drawn_but_the_others_are() {
    let scene = Arc::new(0_u8);
    let mut panics = Panics::default();
    for _ in 0..IN_A_ROW {
        assert!(fail(&mut panics, &scene, at(0)).panicked);
    }
    assert!(!drawn(&mut panics, &scene, at(0)));
    let mut other = false;
    let good = Guid::from_bytes([2; 16]);
    panics.guard(good, &scene, at(0), || other = true);
    assert!(other);
}

#[test]
fn panics_between_good_frames_give_a_profile_up_at_the_limit_in_all() {
    let scene = Arc::new(0_u8);
    let mut panics = Panics::default();
    for _ in 1..IN_ALL {
        fail(&mut panics, &scene, at(0));
        assert!(drawn(&mut panics, &scene, at(0)));
    }
    fail(&mut panics, &scene, at(0));
    assert!(!drawn(&mut panics, &scene, at(0)));
    // However long afterwards.
    assert!(!drawn(&mut panics, &scene, at(3600)));
}

#[test]
fn panics_older_than_ten_minutes_do_not_count() {
    let scene = Arc::new(0_u8);
    let mut panics = Panics::default();
    for minute in 0..3 * IN_ALL as u64 {
        fail(&mut panics, &scene, at(minute * 90));
        assert!(drawn(&mut panics, &scene, at(minute * 90)), "{minute}");
    }
}

fn scene(change: impl FnOnce(&mut Profile), items: &Arc<[DisplayItem]>) -> Arc<Scene> {
    let mut profile = Profile::default();
    change(&mut profile);
    let items = Arc::clone(items);
    Arc::new(Scene { profile, items })
}

#[test]
fn moving_the_window_gives_no_new_tries_and_a_real_change_does() {
    let items: Arc<[DisplayItem]> = Vec::new().into();
    let first = scene(|_| {}, &items);
    let mut panics = Panics::default();
    for _ in 0..IN_A_ROW {
        fail(&mut panics, &first, at(0));
    }
    let moved = scene(
        |profile| {
            (profile.window_x, profile.window_y) = (40, 50);
            profile.target_window = Some(TargetWindow::default());
        },
        &items,
    );
    assert!(!drawn(&mut panics, &moved, at(1)));
    let resized = scene(|profile| profile.width += 1, &items);
    assert!(drawn(&mut panics, &resized, at(2)));
}

#[test]
fn new_elements_give_new_tries_and_the_count_in_all_starts_again() {
    let (old, new) = (Arc::new(0_u8), Arc::new(1_u8));
    let mut panics = Panics::default();
    for _ in 1..IN_ALL {
        fail(&mut panics, &old, at(0));
        drawn(&mut panics, &old, at(0));
    }
    fail(&mut panics, &new, at(0));
    assert!(drawn(&mut panics, &new, at(0)));
}

#[test]
fn a_panic_is_told_the_first_time_and_then_once_a_minute_with_the_count() {
    let scene = Arc::new(0_u8);
    let mut panics = Panics::default();
    let told = fail(&mut panics, &scene, at(0)).say.unwrap();
    assert!(told.contains("boom"), "{told}");
    assert_eq!(fail(&mut panics, &scene, at(1)).say, None);
    assert_eq!(fail(&mut panics, &scene, at(2)).say, None);
    // Given up: what was not told is told when the minute is over, once.
    assert_eq!(panics.guard(PROFILE, &scene, at(59), || {}).say, None);
    let told = panics.guard(PROFILE, &scene, at(60), || {}).say.unwrap();
    assert!(
        told.contains("3 times") && told.contains("given up"),
        "{told}"
    );
    assert_eq!(panics.guard(PROFILE, &scene, at(200), || {}).say, None);
}

fn scratch() -> PathBuf {
    let target = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/tmp");
    let folder = PathBuf::from(target).join(format!("guard-{}", std::process::id()));
    drop(fs::remove_dir_all(&folder));
    folder
}

/// The hook of the process is not installed here: `on_panic` is called as it would be.
#[test]
fn a_caught_panic_leaves_one_report_for_each_profile() {
    let folder = scratch();
    let scene = Arc::new(0_u8);
    let mut panics = Panics::default();
    let mut told = Vec::new();
    for second in 0..u64::from(IN_A_ROW) {
        let outcome = panics.guard(PROFILE, &scene, at(second * 100), || {
            assert!(!on_panic(&folder, &Log::silent(), "boom"));
            panic!("boom");
        });
        told.extend(outcome.say);
    }
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);
    assert!(told[0].contains("report in crash-"), "{}", told[0]);
    drop(fs::remove_dir_all(&folder));
}
