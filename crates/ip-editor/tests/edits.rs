//! Arrows, visibility, locking, property changes and copies of groups.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use std::time::Instant;

use common::{dump, id, item, named, select, session, tree};
use ip_editor::{Arrow, MoveStep, base_mut, kind};
use ip_model::DisplayItem;

#[test]
fn the_step_of_the_arrows_cycles() {
    let mut step = MoveStep::default();
    let mut seen = vec![step.pixels()];
    for _ in 0..4 {
        step = step.next();
        seen.push(step.pixels());
    }
    assert_eq!(seen, [5, 10, 20, 1, 5]);
}

#[test]
fn arrows_move_the_selected_visible_items_that_are_not_locked() {
    let mut editor = session("a b! c~ d");
    select(&mut editor, "a,b,c");
    for arrow in [
        Arrow::Up,
        Arrow::Left,
        Arrow::Left,
        Arrow::Down,
        Arrow::Down,
    ] {
        editor.nudge(arrow, MoveStep::default(), Instant::now());
    }
    assert_eq!(tree(&editor), "a@-10,5 b! c~ d");
    // The buttons of the panel move the hidden one too.
    assert!(editor.panel_can_move());
    editor.nudge_from_panel(Arrow::Left, MoveStep::default(), Instant::now());
    let items = editor.items();
    let x: Vec<i32> = items
        .iter()
        .filter_map(|it| it.base())
        .map(|it| it.x)
        .collect();
    assert_eq!(x, [-15, 0, -5, 0]);
    select(&mut editor, "b");
    assert!(!editor.panel_can_move(), "locked");
}

#[test]
fn an_item_is_hidden_shown_locked_and_unlocked() {
    let mut editor = session("a G[b]");
    let (b, group) = (id(&editor, "b"), id(&editor, "G"));
    let now = Instant::now();
    editor.set_hidden(b, true, now);
    editor.set_locked(group, true, now);
    assert_eq!(tree(&editor), "a G![b~]");
    editor.set_hidden(b, false, now);
    editor.set_locked(group, false, now);
    assert_eq!(tree(&editor), "a G[b]");
    assert!(editor.is_dirty());
}

#[test]
fn a_property_change_is_made_on_the_item_and_published() {
    let mut editor = session("a G[b]");
    let before = editor.items();
    let changed = editor.update_item(id(&editor, "b"), Instant::now(), |item| {
        base_mut(item).unwrap().rotation = 45;
    });
    assert!(changed);
    let rotation = |items: &[DisplayItem]| match &items[1] {
        DisplayItem::Group(group) => group.items[0].base().unwrap().rotation,
        _ => panic!("a group"),
    };
    assert_eq!((rotation(&before), rotation(&editor.items())), (0, 45));
}

#[test]
fn a_property_change_cannot_turn_one_item_into_another() {
    let mut editor = session("G[b]");
    let group = id(&editor, "G");
    assert!(!editor.update_item(group, Instant::now(), |item| {
        *item = DisplayItem::Text(ip_model::TextItem::default());
    }));
    assert_eq!(tree(&editor), "G[b]");
}

#[test]
fn a_copied_group_keeps_its_state_and_moves_with_its_items() {
    // The original loses lock and visibility and leaves the children in place.
    let mut editor = session("G!~[b@1,2]");
    editor.select(id(&editor, "G"));
    editor.duplicate_selected();
    assert_eq!(dump(&editor), "G!~[b@1,2] G!~*@10,10[b@11,12]");
    let copy = &editor.nodes()[1];
    assert_ne!(copy.children()[0].id(), named(&editor, "b").id());
}

#[test]
fn every_item_has_the_kind_of_the_original() {
    let kinds = [
        ("text", "Text"),
        ("sensor", "Sensor"),
        ("table", "Table"),
        ("clock", "Clock"),
        ("calendar", "Calendar"),
        ("image", "Image"),
        ("http", "Http Image"),
        ("sensorimage", "Sensor Image"),
        ("graph", "Graph"),
        ("bar", "Bar"),
        ("donut", "Donut"),
        ("gauge", "Gauge"),
        ("shape", "Shape"),
        ("guide", "Guide"),
    ];
    for (class, expected) in kinds {
        assert_eq!(kind(&item(&format!("x:{class}"), false)), expected);
    }
    assert_eq!(kind(&item("G", true)), "Group");
}

/// The renderer keeps the animation of a chart by the identity of the model.
#[test]
fn a_duplicate_has_identities_of_its_own() {
    let mut editor = session("a:graph G[b:bar]");
    let ids = |editor: &ip_editor::EditSession| {
        let mut all: Vec<_> = editor
            .items()
            .iter()
            .flat_map(|item| match item {
                ip_model::DisplayItem::Group(group) => group.items.clone(),
                other => vec![other.clone()],
            })
            .filter_map(|item| item.base().map(|base| base.id))
            .collect();
        let count = all.len();
        all.dedup();
        all.sort_by_key(|id| format!("{id:?}"));
        all.dedup();
        (count, all.len())
    };
    let rows: Vec<_> = editor.nodes().iter().map(ip_editor::Node::id).collect();
    editor.select(rows[0]);
    editor.add_to_selection(rows[1]);
    editor.duplicate_selected();
    assert_eq!(ids(&editor), (4, 4));
}

#[test]
fn a_correction_reaches_the_items_inside_groups_and_is_no_step() {
    let mut editor = session("a G[b c]");
    let before = editor.items();
    let changed = editor.correct(|item| {
        let DisplayItem::Sensor(sensor) = item else {
            return false;
        };
        let wanted = sensor.base.name != "c";
        if wanted {
            sensor.binding.entry_id = 7;
        }
        wanted
    });
    assert_eq!(changed, 0, "these items are not sensors");
    assert!(!editor.is_dirty());
    assert!(std::sync::Arc::ptr_eq(&before, &editor.items()));

    let moved = editor.correct(|item| {
        base_mut(item).is_some_and(|base| {
            base.x += 1;
            true
        })
    });
    assert_eq!(moved, 3);
    assert_eq!(tree(&editor), "a@1,0 G[b@1,0 c@1,0]");
    assert!(editor.is_dirty());
    assert!(!editor.can_undo());
}
