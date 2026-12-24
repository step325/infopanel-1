//! A file that has more than one name: what is appended to it lands under each of them.
//! Seen on Linux and under Wine; real Windows is to be observed.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::Path;

use ip_platform::has_other_names;

#[test]
fn a_hard_link_gives_a_file_another_name() {
    let name = format!("linked-{}", std::process::id());
    let scratch = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    drop(fs::remove_dir_all(&scratch));
    fs::create_dir_all(&scratch).unwrap();
    let file = scratch.join("one");
    fs::write(&file, "x").unwrap();
    let open = fs::OpenOptions::new().append(true).open(&file).unwrap();
    assert!(!has_other_names(&open).unwrap());
    fs::hard_link(&file, scratch.join("two")).unwrap();
    let again = has_other_names(&open).unwrap();
    fs::remove_dir_all(&scratch).unwrap();
    assert!(again);
}
