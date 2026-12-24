//! What a typed text is worth when the box is left. Nearest:
//! `the_numbers_of_a_text_keep_to_the_limits` (`design_properties.rs`), which types whole
//! numbers on values with nothing hidden.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::Modifiers;
use ip_model::{DisplayItem, SensorItem};

/// The box shows `0` and `80`: what is typed counts, not what was shown.
#[test]
fn the_shown_number_typed_again_replaces_the_hidden_decimals() {
    let dir = TempDir::new();
    let mut item = SensorItem::default();
    item.base.name = "temp".into();
    item.style.font = "Arial".into();
    (item.threshold1, item.threshold2) = (0.0004, 79.9996);
    let mut ui = design(&dir, vec![DisplayItem::Sensor(item)]);
    click_row(&mut ui, "temp", Modifiers::NONE);
    write_number(&mut ui, "≥ Threshold #1", "0");
    write_number(&mut ui, "≥ Threshold #2", "80");
    let DisplayItem::Sensor(item) = first_item(&ui) else {
        panic!("not a sensor");
    };
    assert_eq!((item.threshold1, item.threshold2), (0.0, 80.0));
}

/// Deduced from the source of `NumberBox` 4.2.0 (`Math.Round`, halves to the even
/// number), not observed.
#[test]
fn a_whole_field_rounds_as_dotnet_does_deduced_from_the_source() {
    let dir = TempDir::new();
    let mut ui = detail(state(&dir, &["One"]), Fake::default());
    for (typed, width) in [("2,7", 3), ("2,5", 2), ("3,5", 4)] {
        write_number(&mut ui, "Width", typed);
        assert_eq!(first(&ui).width, width, "{typed}");
    }
}
