//! The old files of the log, when the folder was swapped for a link after the current one
//! was opened. The nearest tests are those of `tests/elevated_log.rs`, where the link is
//! there at the opening and nothing gets this far. Seen with symbolic links of Linux.
#![allow(clippy::unwrap_used)]

use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

use ip_dotnet::{DateTimeValue, DayOfWeek};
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

/// A disk taken away for a while: no line goes through, and the log does not give up.
/// Nearest: `a_link_at_any_level_leaves_the_program_without_a_log_file`, where it does.
#[test]
fn a_data_folder_out_of_reach_is_tried_again_at_the_next_line() {
    let target = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/tmp");
    let folder = PathBuf::from(target).join(format!("log-reach-{}", std::process::id()));
    drop(fs::remove_dir_all(&folder));
    fs::create_dir_all(folder.join("disk/data")).unwrap();
    symlink(folder.join("disk"), folder.join("mount")).unwrap();
    let data = folder.join("mount/data");
    let limits = Limits {
        max_bytes: 1000,
        files: 1,
    };
    let mut files = Files::new(DataDir::strict(&data), &data.join("logs"), limits);
    let time = DateTimeValue {
        year: 2026,
        month: 12,
        day: 24,
        hour: 9,
        minute: 0,
        second: 0,
        ticks: 0,
        day_of_week: DayOfWeek::Thursday,
        offset_minutes: 0,
    };
    fs::rename(folder.join("disk"), folder.join("unplugged")).unwrap();
    let out_of_reach = files.append(time, "lost\n");
    fs::rename(folder.join("unplugged"), folder.join("disk")).unwrap();
    let again = files.append(time, "kept\n");
    let text = fs::read_to_string(data.join("logs/infopanel-20261224.log"));
    fs::remove_dir_all(&folder).unwrap();
    assert_eq!((out_of_reach, again), (Ok(()), Ok(())));
    assert_eq!(text.unwrap(), "kept\n");
}
