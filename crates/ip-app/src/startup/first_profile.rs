//! "Profile 1", which the program creates when there is none (`App.xaml.cs:349-376`).

use ip_model::{
    DisplayItem, DisplayItems, ItemBase, Listed, Profile, Profiles, TextItem, TextStyle,
};
use ip_render::FontLibrary;
use ip_store::{Store, new_guid};

use crate::AppError;

const TEXTS: [(&str, i32); 2] = [
    ("Go to Design tab to start your journey.", 100),
    ("Drag this panel to reposition.", 150),
];

fn text(name: &str, y: i32) -> DisplayItem {
    DisplayItem::Text(TextItem {
        base: ItemBase {
            name: name.to_owned(),
            x: 50,
            y,
            ..ItemBase::default()
        },
        style: TextStyle {
            font: "Arial".to_owned(),
            italic: true,
            ..TextStyle::default()
        },
        ..TextItem::default()
    })
}

/// Creates the profile with its two texts, saves both and returns the list.
pub(super) fn create(store: &Store) -> Result<Profiles, AppError> {
    let profile = Profile {
        guid: new_guid()?,
        name: "Profile 1".to_owned(),
        active: true,
        // Of new elements: the first family of the PC, as the C# takes.
        font: FontLibrary::new()
            .families()
            .into_iter()
            .next()
            .unwrap_or_default(),
        ..Profile::default()
    };
    let items = DisplayItems {
        items: TEXTS.iter().map(|&(name, y)| text(name, y)).collect(),
        ..DisplayItems::default()
    };
    // The elements first: a list never names a profile without them.
    store.save_items(&profile.guid, &items)?;
    let profiles = Profiles {
        profiles: vec![Listed::Known(profile)],
        ..Profiles::default()
    };
    store.save_profiles(&profiles)?;
    Ok(profiles)
}
