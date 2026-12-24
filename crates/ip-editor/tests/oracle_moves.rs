//! Dragging with step, guides and axis lock, and the arrow keys, against the Windows
//! program run by `tools/oracle/editor-gestures`: every value here is observed.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use std::time::Instant;

use common::{dump, measure, point, select, session, turned};
use ip_editor::{Button, EditKey, Modifiers, MoveStep, Pointer, Pressed, Stage, Surface};

/// The step whose button shows this many pixels.
fn step(pixels: &str) -> MoveStep {
    let mut step = MoveStep::default();
    while step.pixels().to_string() != pixels {
        step = step.next();
    }
    step
}

#[test]
fn a_drag_snaps_and_locks_as_the_original_does() {
    let table = include_str!("data/oracle/moves.tsv");
    for row in table
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
    {
        let mut session = turned(row[0], row[1]);
        select(&mut session, row[2]);
        let stage = Stage {
            measure: &measure,
            step: step(row[3]),
            handle_reach: 4.0,
            now: Instant::now(),
        };
        let mut pointer = Pointer::new(Surface::Overlay);
        let start = point(row[4], row[5]);
        let pressed = pointer.press(
            &mut session,
            &stage,
            start,
            Button::Left,
            Modifiers::default(),
        );
        // The original drags nothing when the press misses the selection.
        assert!(matches!(pressed, Pressed::Drag | Pressed::MoveWindow));
        let mut seen = Vec::new();
        for one in row[6].split(';') {
            let parts: Vec<&str> = one.split(',').collect();
            let modifiers = Modifiers {
                shift: parts[2] == "1",
                ..Modifiers::default()
            };
            pointer.moved(&mut session, &stage, point(parts[0], parts[1]), modifiers);
            seen.push(dump(&session));
        }
        pointer.release(&mut session, &stage);
        seen.push(dump(&session));
        assert_eq!(seen.join("|"), row[7], "{:?}", &row[..7]);
    }
    assert_eq!(table.lines().count(), 400);
}

#[test]
fn the_arrows_and_delete_do_what_the_keys_of_the_overlay_do() {
    let table = include_str!("data/oracle/keys.tsv");
    for row in table
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
    {
        let mut session = session(row[0]);
        select(&mut session, row[1]);
        let key = match row[3] {
            "Up" => EditKey::Up,
            "Down" => EditKey::Down,
            "Left" => EditKey::Left,
            "Right" => EditKey::Right,
            _ => EditKey::Delete,
        };
        session.key(key, step(row[2]), Instant::now());
        assert_eq!(dump(&session), row[4], "{row:?}");
    }
    assert_eq!(table.lines().count(), 135);
}

#[test]
fn an_arrow_during_a_drag_leaves_it_going_as_the_original_does() {
    let table = include_str!("data/oracle/interrupted.tsv");
    let mut wrong = Vec::new();
    for row in table
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
    {
        let mut session = session(row[0]);
        select(&mut session, row[1]);
        let stage = Stage {
            measure: &measure,
            step: step(row[2]),
            handle_reach: 4.0,
            now: Instant::now(),
        };
        let mut pointer = Pointer::new(Surface::Overlay);
        let (start, held) = (point("5", "5"), Modifiers::default());
        pointer.press(&mut session, &stage, start, Button::Left, held);
        let mut seen = Vec::new();
        for event in row[3].split(';') {
            if let Some((x, y)) = event.split_once(',') {
                pointer.moved(&mut session, &stage, point(x, y), held);
            } else {
                session.key(arrow(event), stage.step, stage.now);
            }
            seen.push(dump(&session));
        }
        pointer.release(&mut session, &stage);
        seen.push(dump(&session));
        if seen.join("|") != row[4] {
            wrong.push(format!("{:?} gave {}", &row[..4], seen.join("|")));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert_eq!(table.lines().count(), 14);
}

fn arrow(name: &str) -> EditKey {
    match name {
        "Up" => EditKey::Up,
        "Down" => EditKey::Down,
        "Left" => EditKey::Left,
        _ => EditKey::Right,
    }
}
