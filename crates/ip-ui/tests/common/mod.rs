//! Temporary data folders, a state with saved profiles and a backend that records.
// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(dead_code, unused_imports, unused_macros)]
#![allow(clippy::unwrap_used, clippy::panic)]

mod backend;
mod catalog;
mod design;
mod folder;
mod harness;
mod hotkeys;
mod pages;
mod panels;
mod plugins;
mod usb;

pub use backend::{Fake, monitor};
pub use catalog::*;
pub use design::*;
pub use folder::TempDir;
pub use harness::{
    Ui, choose, click, click_last, clicking, enter, enter_and_leave, frame, harness, key_pressed,
    menu, on_page, same_frame, says, shows, told, type_in, type_number, write, write_number,
};
pub use hotkeys::*;
pub use pages::{detail, first, settings, settings_page};
pub use panels::*;
pub use plugins::*;
pub use usb::*;

use ip_model::{DisplayItem, DisplayItems, Guid, Listed, Profile, Profiles, Settings, TextItem};
use ip_store::{DataDir, Store};
use ip_ui::AppState;

pub fn profile(number: u8, name: &str) -> Profile {
    let mut bytes = [0; 16];
    bytes[15] = number;
    Profile {
        guid: Guid::from_bytes(bytes),
        name: name.to_owned(),
        font: "Arial".to_owned(),
        ..Profile::default()
    }
}

/// A list with one text item.
pub fn one_text(name: &str) -> DisplayItems {
    let mut text = TextItem::default();
    text.base.name = name.to_owned();
    DisplayItems {
        items: vec![DisplayItem::Text(text)],
        ..DisplayItems::default()
    }
}

/// A state over a data folder holding these profiles, each with one item.
pub fn state(dir: &TempDir, names: &[&str]) -> AppState {
    let store = Store::new(DataDir::new(dir.path().join("data")));
    let mut list = Profiles {
        profiles: Vec::new(),
        format: Default::default(),
    };
    for (number, name) in (1..).zip(names) {
        list.profiles.push(Listed::Known(profile(number, name)));
    }
    store.save_profiles(&list).unwrap();
    for (number, name) in (1..).zip(names) {
        store
            .save_items(&profile(number, name).guid, &one_text(name))
            .unwrap();
    }
    AppState::new(store, Settings::default(), list)
}

/// The guid of the profile made `number`th by [`state`].
pub fn guid(number: u8) -> Guid {
    profile(number, "").guid
}

pub fn names(state: &AppState) -> Vec<String> {
    state.known_profiles().map(|p| p.name.clone()).collect()
}

/// The names of the items saved for a profile.
pub fn item_names(state: &AppState, profile: &Guid) -> Vec<String> {
    let list = state.store.load_items(profile).unwrap().value().unwrap();
    let name = |item: &DisplayItem| item.base().map(|base| base.name.clone());
    list.items.iter().filter_map(name).collect()
}

/// The names of the profiles on disk.
pub fn saved_names(state: &AppState) -> Vec<String> {
    let list = state.store.load_profiles().unwrap().value().unwrap();
    let known = list.profiles.iter().filter_map(Listed::known);
    known.map(|p| p.name.clone()).collect()
}
