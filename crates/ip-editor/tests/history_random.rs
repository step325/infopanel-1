//! Any run of operations can be undone back to the first list and redone to the last.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use std::time::{Duration, Instant};

use common::{item, session};
use ip_editor::{Arrow, EditSession, ListEnd, ListStep, MoveStep, NewItem};

/// A small generator of its own, so that a failure can be repeated.
struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (self.0 >> 33) as usize % limit.max(1)
    }
}

fn operate(editor: &mut EditSession, random: &mut Random, now: Instant) {
    let ids: Vec<_> = editor.nodes().iter().map(|node| node.id()).collect();
    if let Some(id) = ids.get(random.below(ids.len())) {
        editor.toggle(*id);
    }
    match random.below(10) {
        0 => drop(editor.add_item(item("n", false))),
        1 => drop(editor.add(&NewItem::Group)),
        2 => editor.delete_selected(),
        3 => editor.duplicate_selected(),
        4 => editor.shift_selected(ListStep::Up),
        5 => editor.shift_selected(ListStep::Down),
        6 => editor.send_selected_to(ListEnd::First),
        7 => editor.nudge(Arrow::Left, MoveStep::default(), now),
        8 => {
            if let Some(first) = editor.first_selected() {
                editor.dissolve(first);
            }
        }
        _ => editor.clear_selection(),
    }
}

#[test]
fn undo_returns_to_the_start_and_redo_to_the_end() {
    for seed in 0..200 {
        let mut random = Random(seed);
        let mut editor = session("a G[b c] d H![e]");
        let first = editor.items().to_vec();
        let mut now = Instant::now();
        for _ in 0..30 {
            now += Duration::from_secs(1);
            operate(&mut editor, &mut random, now);
        }
        let last = editor.items().to_vec();
        while editor.undo() {}
        assert_eq!(editor.items().to_vec(), first, "undo, seed {seed}");
        while editor.redo() {}
        assert_eq!(editor.items().to_vec(), last, "redo, seed {seed}");
    }
}
