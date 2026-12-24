//! Copy and paste, which the Windows program lacks: the rules of adding, the offset of
//! duplicating, and the files of the images.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::{TempDir, dump, id, item, profile, select, session, tree};
use ip_editor::{EditSession, base_mut};
use ip_model::{DisplayItem, DisplayItems, Guid, Profile};
use ip_store::{DataDir, Store};

fn store(folder: &TempDir) -> Store {
    Store::new(DataDir::new(folder.path()))
}

#[test]
fn copies_go_where_new_items_go_and_become_the_selection() {
    let folder = TempDir::new();
    let mut editor = session("a G[b c] H![d]");
    select(&mut editor, "a,c");
    let copied = editor.copy().unwrap();
    editor.select(id(&editor, "G"));
    assert_eq!(
        editor.paste(&copied, &store(&folder)).unwrap(),
        Vec::<String>::new()
    );
    assert_eq!(dump(&editor), "a G[b c a*@10,10 c*@10,10] H![d]");
    assert!(editor.undo());
    assert_eq!(tree(&editor), "a G[b c] H![d]");
}

#[test]
fn a_copied_group_is_pasted_at_the_top_level_with_its_items() {
    let folder = TempDir::new();
    let mut editor = session("G[b] a");
    editor.select(id(&editor, "G"));
    let copied = editor.copy().unwrap();
    editor.select(id(&editor, "b"));
    editor.paste(&copied, &store(&folder)).unwrap();
    assert_eq!(dump(&editor), "G[b] a G*@10,10[b@10,10]");
}

#[test]
fn there_is_nothing_to_copy_without_a_selection() {
    assert!(session("a").copy().is_none());
}

fn picture(name: &str) -> DisplayItem {
    let mut built = item("p:image", false);
    base_mut(&mut built).unwrap().name = name.to_owned();
    if let DisplayItem::Image(image) = &mut built {
        image.image.relative_path = true;
        image.image.file_path = Some(name.to_owned());
    }
    built
}

fn other(number: u8) -> Profile {
    Profile {
        guid: Guid::from_bytes([number; 16]),
        ..profile()
    }
}

fn file_of(item: &DisplayItem) -> Option<&str> {
    match item {
        DisplayItem::Image(image) => image.image.file_path.as_deref(),
        _ => None,
    }
}

#[test]
fn images_pasted_into_another_profile_bring_their_files() {
    let folder = TempDir::new();
    let store = store(&folder);
    let (from, to) = (other(1), other(2));
    for (profile, content) in [(&from, "new"), (&to, "old")] {
        std::fs::create_dir_all(store.dir().assets(&profile.guid)).unwrap();
        std::fs::write(store.dir().assets(&profile.guid).join("logo.png"), content).unwrap();
    }
    let list = DisplayItems {
        items: vec![
            picture("logo.png"),
            picture("gone.png"),
            picture("../x.png"),
        ],
        ..DisplayItems::default()
    };
    let mut source = EditSession::new(from, list);
    for node in source.nodes().to_vec() {
        source.add_to_selection(node.id());
    }
    let mut target = EditSession::new(to.clone(), DisplayItems::default());
    let missing = target.paste(&source.copy().unwrap(), &store).unwrap();
    assert_eq!(missing, ["gone.png", "../x.png"]);
    assert_eq!(file_of(&target.items()[0]), Some("logo (2).png"));
    let brought = store.dir().assets(&to.guid).join("logo (2).png");
    assert_eq!(std::fs::read_to_string(brought).unwrap(), "new");
}
