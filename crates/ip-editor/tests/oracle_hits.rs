//! Which item is under a point, against the Windows program run by
//! `tools/oracle/editor-gestures`: every value here is observed, not deduced.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use std::time::Instant;

use common::{dump, measure, point, select, turned};
use ip_editor::{Bounds, Button, Modifiers, MoveStep, Pointer, Pressed, Stage, Surface, contains};

fn rows(table: &str) -> impl Iterator<Item = Vec<&str>> {
    table.lines().map(|line| line.split('\t').collect())
}

#[test]
fn a_point_is_inside_a_rotated_item_where_the_original_says_so() {
    let table = include_str!("data/oracle/hits.tsv");
    for row in rows(table) {
        let number = |at: usize| row[at].parse::<i32>().unwrap() as f32;
        let (x, y, width, height) = (number(1), number(2), number(3), number(4));
        let bounds = match row[0] {
            "guide" => Bounds::new(x - width / 2.0, y - 5.0, x + width / 2.0, y + 5.0),
            _ => Bounds::new(x, y, x + width, y + height),
        };
        let rotation = row[5].parse().unwrap();
        let inside = contains(bounds, rotation, point(row[6], row[7]));
        assert_eq!(inside, row[8] == "1", "{row:?}");
    }
    assert_eq!(table.lines().count(), 4200);
}

#[test]
fn clicks_on_the_overlay_select_and_start_what_the_original_does() {
    let table = include_str!("data/oracle/clicks.tsv");
    let stage = Stage {
        measure: &measure,
        step: MoveStep::default(),
        handle_reach: 4.0,
        now: Instant::now(),
    };
    for row in rows(table) {
        let mut session = turned(row[0], row[1]);
        let mut profile = session.profile().clone();
        profile.drag = row[5] == "1";
        session.set_profile(profile);
        select(&mut session, row[2]);
        let button = match row[3] {
            "left" => Button::Left,
            _ => Button::Middle,
        };
        let modifiers = Modifiers {
            extend: row[4] == "1",
            ..Modifiers::default()
        };
        let mut pointer = Pointer::new(Surface::Overlay);
        let at = point(row[6], row[7]);
        let outcome = match pointer.press(&mut session, &stage, at, button, modifiers) {
            Pressed::Drag => "drag",
            Pressed::MoveWindow => "window",
            _ => "none",
        };
        assert_eq!(
            (dump(&session).as_str(), outcome),
            (row[8], row[9]),
            "{row:?}"
        );
    }
    assert_eq!(table.lines().count(), 840);
}
