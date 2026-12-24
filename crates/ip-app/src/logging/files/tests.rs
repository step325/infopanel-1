//! The old files of the log, when the folder was swapped for a link after the current one
//! was opened. The nearest tests are those of `tests/elevated_log.rs`, where the link is
//! there at the opening and nothing gets this far. Seen with symbolic links of Linux.
#![allow(clippy::unwrap_used)]

use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

use ip_store::DataDir;

use super::{Files, present};
use crate::logging::Limits;

#[test]
fn old_files_are_not_removed_through_a_link() {
    let target = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/tmp");
    let folder = PathBuf::from(target).join(format!("log-forget-{}", std::process::id()));
    drop(fs::remove_dir_all(&folder));
    let (outside, data) = (folder.join("outside"), folder.join("data"));
    fs::create_dir_all(&outside).unwrap();
    fs::create_dir_all(&data).unwrap();
    for day in ["20260101", "20260102", "20260103"] {
        fs::write(outside.join(format!("infopanel-{day}.log")), "not ours").unwrap();
    }
    let logs = data.join("logs");
    symlink(&outside, &logs).unwrap();
    let limits = Limits {
        max_bytes: 1000,
        files: 1,
    };
    Files::new(DataDir::strict(&data), &logs, limits).forget_old();
    let left = present(&outside).len();
    // And in a real folder they go.
    fs::remove_file(&logs).unwrap();
    fs::rename(&outside, &logs).unwrap();
    Files::new(DataDir::strict(&data), &logs, limits).forget_old();
    let kept = present(&logs);
    fs::remove_dir_all(&folder).unwrap();
    assert_eq!(left, 3);
    assert_eq!(kept, ["infopanel-20260103.log"]);
}
