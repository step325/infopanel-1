use std::path::PathBuf;
use std::time::Duration;

use ip_svg::Reader;

use crate::image::helper_path;
use crate::image::store::{Drawing, ImageStore, Wanted};

const TIME: Duration = Duration::from_secs(30);
/// What a box of 100 by 100 takes.
const FULL: usize = 40_000;

/// A blue square of 10 by 10 under `name`, as long as every other.
fn file(name: &str) -> String {
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"10\" height=\"10\">\
         <!--{}--><rect width=\"10\" height=\"10\" fill=\"#0000ff\"/></svg>",
        " ".repeat(512),
    );
    let name = format!("ip-render-budget-{}-{name}.svg", std::process::id());
    let path: PathBuf = std::env::temp_dir().join(name);
    std::fs::write(&path, svg).unwrap();
    path.to_string_lossy().into_owned()
}

fn settle(store: &mut ImageStore, now: Duration) {
    assert!(store.loader.wait(TIME));
    store.receive(now);
}

fn loaded(store: &mut ImageStore, source: &str) {
    let found = store.get(source, Wanted::default(), Duration::ZERO);
    assert!(found.is_none());
    settle(store, Duration::ZERO);
}

/// The width of the drawing shown for a box of `side`, once everything has arrived.
fn width(store: &mut ImageStore, source: &str, side: u32, now: Duration) -> Option<u32> {
    let _ = store.svg(source, (side, side), now);
    settle(store, now);
    match store.svg(source, (side, side), now) {
        Drawing::Shown(shown) => Some(shown.size.0),
        _ => None,
    }
}

fn store() -> ImageStore {
    let mut store = ImageStore::default();
    store.loader.svg = Some(Reader::new(helper_path::svg_reader()).with_limit(TIME));
    store
}

/// What does not fit is drawn smaller, to be stretched; what has not been shown for a
/// while makes room.
#[test]
fn the_drawn_pixels_stay_within_the_budget() {
    let mut store = store();
    store.budget.pixels = 2 * FULL + FULL / 2;
    let sources = ["a", "b", "c", "d"].map(file);
    for source in &sources {
        loaded(&mut store, source);
    }
    let sides = sources
        .each_ref()
        .map(|source| width(&mut store, source, 100, Duration::ZERO));
    assert_eq!(sides, [Some(100), Some(100), Some(50), Some(50)]);
    assert!(store.held() <= store.budget.pixels, "{}", store.held());
    // Only the last is still on screen.
    let later = Duration::from_secs(5);
    assert_eq!(width(&mut store, &sources[3], 90, later), Some(90));
    assert!(store.held() <= store.budget.pixels, "{}", store.held());
    for source in sources {
        std::fs::remove_file(source).unwrap();
    }
}

/// As after a change of profile, while the drawings of the one before still count.
#[test]
fn a_reduced_drawing_is_asked_again_once_there_is_room() {
    let mut store = store();
    store.budget.pixels = FULL + FULL / 2;
    let sources = ["h", "i"].map(file);
    for source in &sources {
        loaded(&mut store, source);
    }
    let start = Duration::ZERO;
    assert_eq!(width(&mut store, &sources[0], 100, start), Some(100));
    assert_eq!(width(&mut store, &sources[1], 100, start), Some(50));
    // Both still shown: there is no room for the whole size, and nothing is asked.
    for second in [3, 6] {
        let now = Duration::from_secs(second);
        let _ = store.svg(&sources[0], (100, 100), now);
        let _ = store.svg(&sources[1], (100, 100), now);
        assert!(!store.loader.pending(), "{second}");
    }
    let later = Duration::from_secs(9);
    assert_eq!(width(&mut store, &sources[1], 100, later), Some(100));
    assert!(store.held() <= store.budget.pixels, "{}", store.held());
    for source in sources {
        std::fs::remove_file(source).unwrap();
    }
}

/// The room of the reduced drawing is there for the whole one that replaces it.
#[test]
fn a_reduced_drawing_counts_as_room_for_the_whole_one() {
    let mut store = store();
    store.budget.pixels = FULL + FULL / 10;
    let sources = ["j", "k"].map(file);
    for source in &sources {
        loaded(&mut store, source);
    }
    let start = Duration::ZERO;
    assert_eq!(width(&mut store, &sources[0], 90, start), Some(90));
    assert_eq!(width(&mut store, &sources[1], 100, start), Some(50));
    store.invalidate(&sources[0]);
    let later = Duration::from_secs(3);
    assert_eq!(width(&mut store, &sources[1], 100, later), Some(100));
    assert!(store.held() <= store.budget.pixels, "{}", store.held());
    for source in sources {
        std::fs::remove_file(source).unwrap();
    }
}

/// Idle drawings, as those of a gauge not on screen, are not lost to a try that fails.
#[test]
fn nothing_is_dropped_for_a_whole_drawing_that_would_not_fit() {
    let mut store = store();
    store.budget.pixels = FULL + FULL / 2;
    let sources = ["l", "m", "n"].map(file);
    for source in &sources {
        loaded(&mut store, source);
    }
    let start = Duration::ZERO;
    assert_eq!(width(&mut store, &sources[0], 50, start), Some(50));
    assert_eq!(width(&mut store, &sources[1], 100, start), Some(100));
    assert_eq!(width(&mut store, &sources[2], 100, start), Some(50));
    // The first is no longer shown, the others are.
    let later = Duration::from_secs(3);
    let _ = store.svg(&sources[1], (100, 100), later);
    let _ = store.svg(&sources[2], (100, 100), later);
    assert!(!store.loader.pending());
    assert_eq!(store.held(), store.budget.pixels);
    for source in sources {
        std::fs::remove_file(source).unwrap();
    }
}

#[test]
fn the_files_held_stay_within_their_budget() {
    let mut store = store();
    let sources = ["e", "f", "g"].map(file);
    let length = std::fs::metadata(&sources[0]).unwrap().len() as usize;
    store.budget.files = 2 * length;
    for source in &sources {
        loaded(&mut store, source);
    }
    let sizes = sources
        .each_ref()
        .map(|source| store.asset(source).map(|asset| asset.size()));
    assert_eq!(sizes, [Some((10, 10)), Some((10, 10)), Some((0, 0))]);
    let errors = store.take_errors();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].reason, "the SVG files held are too large");
    for source in sources {
        std::fs::remove_file(source).unwrap();
    }
}
