//! A file written by hand may hold NaN, which is never equal to itself: showing such an
//! item changes nothing. Nearest: `the_numbers_of_a_gauge_keep_to_the_limits`
//! (`design_gauge.rs`), whose file is at the limit of lines and whose gauge is edited.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::Modifiers;
use ip_model::{DisplayItem, GaugeItem};
use ip_ui::Change;

#[test]
fn showing_a_gauge_with_nan_changes_nothing() {
    let dir = TempDir::new();
    let mut gauge = GaugeItem {
        min_value: f64::NAN,
        ..GaugeItem::default()
    };
    gauge.base.name = "g".into();
    let mut ui = design(&dir, vec![DisplayItem::Gauge(gauge)]);
    click_row(&mut ui, "g", Modifiers::NONE);
    for _ in 0..5 {
        ui.step();
    }
    assert!(read!(&ui, DisplayItem::Gauge).min_value.is_nan());
    assert!(!session(&ui).is_dirty() && !session(&ui).can_undo());
    let item = |change: &Change| matches!(change, Change::Items(_));
    assert!(!told(&ui).iter().any(item), "{:?}", told(&ui));
}
