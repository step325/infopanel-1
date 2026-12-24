#![allow(clippy::panic, clippy::unwrap_used)]

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use ip_model::Guid;
use ip_store::DataDir;

use super::{IN_A_ROW, IN_ALL, Outcome, Panics, SameDrawing};
use crate::crash::on_panic;
use crate::logging::Log;

mod same_drawing;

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
fn a_panic_is_told_the_first_time_and_giving_up_at_once() {
    let scene = Arc::new(0_u8);
    let mut panics = Panics::default();
    let told = fail(&mut panics, &scene, at(0)).say.unwrap();
    assert!(told.contains("boom"), "{told}");
    assert!(told.contains("will be given up after"), "{told}");
    assert_eq!(fail(&mut panics, &scene, at(0)).say, None);
    // Within the minute: the window may be closed before it is over.
    let told = fail(&mut panics, &scene, at(0)).say.unwrap();
    assert!(
        told.contains("3 times") && told.contains("given up, its window"),
        "{told}"
    );
    assert_eq!(panics.guard(PROFILE, &scene, at(1), || {}).say, None);
    assert_eq!(panics.guard(PROFILE, &scene, at(200), || {}).say, None);
}

#[test]
fn what_was_not_told_within_the_minute_is_told_when_it_is_over() {
    let scene = Arc::new(0_u8);
    let mut panics = Panics::default();
    fail(&mut panics, &scene, at(0));
    assert_eq!(fail(&mut panics, &scene, at(1)).say, None);
    assert_eq!(panics.guard(PROFILE, &scene, at(59), || {}).say, None);
    let told = panics.guard(PROFILE, &scene, at(60), || {}).say.unwrap();
    assert!(
        told.contains("2 times") && told.contains("still tried"),
        "{told}"
    );
    assert_eq!(panics.guard(PROFILE, &scene, at(200), || {}).say, None);
}

#[test]
fn a_profile_given_up_again_after_a_change_is_told_again() {
    let (old, new) = (Arc::new(0_u8), Arc::new(1_u8));
    let mut panics = Panics::default();
    for scene in [&old, &new] {
        let said: Vec<String> = (0..IN_A_ROW)
            .filter_map(|_| fail(&mut panics, scene, at(0)).say)
            .collect();
        let last = said.last().unwrap();
        assert!(last.contains("given up, its window"), "{said:?}");
    }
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
            let data = DataDir::new(&folder);
            assert!(!on_panic(&data, &folder, &Log::silent(), "boom"));
            panic!("boom");
        });
        told.extend(outcome.say);
    }
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);
    assert!(told[0].contains("report in crash-"), "{}", told[0]);
    drop(fs::remove_dir_all(&folder));
}
