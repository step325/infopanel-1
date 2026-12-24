//! The places of the windows on their way to the list of profiles, read and written.

use ip_model::{Guid, Listed, Profile};
use ip_overlay::{OverlayEvent, Placed};
use ip_store::{Peeked, Store};

/// A profile as `profiles.xml` holds it now.
pub fn written(store: &Store, guid: Guid) -> Profile {
    let Peeked::Read(list) = store.peek_profiles().unwrap() else {
        panic!("no list of profiles");
    };
    let mut known = list.profiles.iter().filter_map(Listed::known);
    known.find(|p| p.guid == guid).unwrap().clone()
}

/// The user drags the window there.
pub fn moved_to(window_x: i32, window_y: i32) -> OverlayEvent {
    OverlayEvent::Moved(Placed {
        target_window: None,
        window_x,
        window_y,
    })
}
