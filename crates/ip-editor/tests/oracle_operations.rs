//! The buttons of the list, the drag on the canvas and the search, against what the C#
//! functions did on the same lists (`tools/oracle/editor`). Observed, not deduced.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use std::time::Instant;

use common::{dump, item, select, session};
use ip_editor::{Bounds, EditSession, ListEnd, ListStep, NewItem};
use ip_model::DisplayItem;

fn run(session: &mut EditSession, operation: &str) {
    match operation {
        "up" => session.shift_selected(ListStep::Up),
        "down" => session.shift_selected(ListStep::Down),
        "top" => session.send_selected_to(ListEnd::First),
        "end" => session.send_selected_to(ListEnd::Last),
        "delete" => session.delete_selected(),
        "duplicate" => session.duplicate_selected(),
        "add" => drop(session.add_item(item("N", false))),
        "group" => drop(session.add(&NewItem::Group).unwrap()),
        other => panic!("unknown operation {other}"),
    }
}

/// A copied group differs on purpose: the C# copy loses lock and visibility, leaves its
/// children on top of the originals and keeps those selected.
fn without_the_fixed_defects(dump: &str) -> String {
    let plain = dump.replace(['*', '!', '~'], "");
    plain.replace("@10,10", "")
}

#[test]
fn the_list_buttons_do_what_the_original_does() {
    let cases = include_str!("data/oracle/operations.tsv");
    let mut wrong = Vec::new();
    for line in cases.lines() {
        let [list, selection, operation, expected] = line.split('\t').collect::<Vec<_>>()[..]
        else {
            panic!("bad line {line}");
        };
        let mut editor = session(list);
        select(&mut editor, selection);
        run(&mut editor, operation);
        let (mut got, mut wanted) = (dump(&editor), expected.to_owned());
        let copies_a_group =
            operation == "duplicate" && selection.split(',').any(|name| name == "G" || name == "H");
        if copies_a_group {
            got = without_the_fixed_defects(&got);
            wanted = without_the_fixed_defects(&wanted);
        }
        if got != wanted {
            wrong.push(format!(
                "{list} | {selection} | {operation}: {got} != {wanted}"
            ));
        }
    }
    assert!(cases.lines().count() > 600);
    assert_eq!(wrong, Vec::<String>::new());
}

/// The bounds the oracle gives its shapes.
fn bounds(item: &DisplayItem) -> Option<Bounds> {
    let base = item.base()?;
    let (x, y) = (base.x as f32, base.y as f32);
    Some(Bounds::new(x, y, x + 10.0, y + 10.0))
}

#[test]
fn a_drag_moves_items_between_groups_as_the_original_does() {
    let cases = include_str!("data/oracle/drags.tsv");
    let mut wrong = Vec::new();
    for line in cases.lines() {
        let [list, selection, by, expected] = line.split('\t').collect::<Vec<_>>()[..] else {
            panic!("bad line {line}");
        };
        let (dx, dy) = by.split_once(',').unwrap();
        let mut editor = session(list);
        select(&mut editor, selection);
        editor.begin_drag();
        editor.move_selected(dx.parse().unwrap(), dy.parse().unwrap(), Instant::now());
        editor.hover(&bounds);
        editor.end_drag(&bounds);
        if dump(&editor) != expected {
            wrong.push(format!(
                "{selection} by {by}: {} != {expected}",
                dump(&editor)
            ));
        }
    }
    assert!(cases.lines().count() > 90);
    assert_eq!(wrong, Vec::<String>::new());
}

#[test]
fn the_search_shows_the_rows_the_original_shows() {
    for line in include_str!("data/oracle/search.tsv").lines() {
        let [list, query, expected] = line.split('\t').collect::<Vec<_>>()[..] else {
            panic!("bad line {line}");
        };
        let mut editor = session(list);
        let shown = editor.search(query);
        let names: Vec<String> = editor
            .nodes()
            .iter()
            .filter(|node| shown.contains(&node.id()))
            .map(|node| node.item().base().unwrap().name.replace(' ', "_"))
            .collect();
        assert_eq!(names.join(" "), expected, "query {query:?}");
    }
}
