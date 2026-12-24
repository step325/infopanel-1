//! The number left where the junctions of others are followed. The nearest tests are
//! those of `instance_number.rs`, which cannot say that Windows follows them.

#![allow(clippy::unwrap_used)]

use std::fs;

use ip_store::DataDir;

use super::{beside, forget_unless_followed, record_process};

/// Decision 15: deleting with the rights of an administrator after a check leaves the
/// same race as writing, and a number left behind is believed only of this program.
#[test]
fn the_number_stays_where_junctions_are_followed() {
    let folder = std::env::temp_dir().join(format!("ip-platform-pid-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    let data = DataDir::new(&folder);
    let number = beside(&folder, ".pid");
    record_process(&data).unwrap();
    forget_unless_followed(&data, true).unwrap();
    assert!(number.is_file(), "left where it is");
    forget_unless_followed(&data, false).unwrap();
    assert!(!number.exists());
    fs::remove_dir_all(&folder).unwrap();
}
