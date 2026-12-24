use std::fs;
use std::time::{Duration, UNIX_EPOCH};

use ip_store::DataDir;

use super::{latest, load, read, session, stamp};

/// The unix time of a line, in milliseconds.
#[test]
fn a_line_is_dated_by_its_first_thirty_characters() {
    assert_eq!(stamp("1970-01-01 00:00:00.000 +00:00 x"), Some(0));
    assert_eq!(
        stamp("2024-12-24 10:00:00.500 +01:00"),
        Some(1_735_030_800_500)
    );
    assert_eq!(
        stamp("2024-03-01 00:00:00.000 -03:45"),
        Some(1_709_264_700_000)
    );
    for bad in [
        "",
        "   at trace",
        "2024-12-24 10:00:00.500",
        "2024-13-24 10:00:00.500 +01:00",
        "2024-12-24T10:00:00.500 +01:00",
        "éééééééééééééééééééééééééééééé",
    ] {
        assert_eq!(stamp(bad), None, "{bad}");
    }
}

/// Observed with `tools/oracle/ui-pages`, which also shows that the original cuts the
/// offset at 29 characters and reads `+05:30` as `+05:03`.
#[test]
fn only_the_lines_of_this_run_are_kept() {
    let log = "2024-12-24 09:59:59.000 +01:00 [INF] before\n   at trace of before\n\
        2024-12-24 10:00:00.499 +01:00 [INF] just before\n\
        2024-12-24 10:00:00.500 +01:00 [INF] at start\n   at trace of the session\n\
        2024-12-24 09:00:01.000 +00:00 [INF] other offset, after\n\
        2024-12-24 08:00:00.000 +00:00 [INF] other offset, before\n\
        2024-12-24 11:00:00.000 +01:00 [ERR] after";
    let since = UNIX_EPOCH + Duration::from_millis(1_735_030_800_500);
    let kept = "2024-12-24 10:00:00.500 +01:00 [INF] at start\n   at trace of the session\n\
        2024-12-24 09:00:01.000 +00:00 [INF] other offset, after\n\
        2024-12-24 11:00:00.000 +01:00 [ERR] after\n";
    assert_eq!(session(log, Some(since)), kept);
    assert_eq!(session("a\nb", None), "a\nb\n");
}

#[test]
fn the_newest_log_of_the_program_is_read_from_its_end() {
    let folder = std::env::temp_dir().join(format!("ip-ui-logs-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    let dir = DataDir::new(&folder);
    assert_eq!(latest(&dir, &folder).unwrap(), None);
    let old = folder.join("infopanel-1.log");
    let new = folder.join("infopanel-2.log");
    fs::write(&new, "one\ntwo\nthree\n").unwrap();
    fs::write(&old, "old\n").unwrap();
    fs::write(folder.join("z.log"), "not ours\n").unwrap();
    let past = std::time::SystemTime::now() - Duration::from_secs(3600);
    let file = fs::File::options().write(true).open(&old).unwrap();
    file.set_modified(past).unwrap();
    assert_eq!(latest(&dir, &folder).unwrap(), Some(new.clone()));
    assert_eq!(read(&new, 100).unwrap(), "one\ntwo\nthree\n");
    // Cut inside a line: what is left of it is dropped.
    assert_eq!(read(&new, 8).unwrap(), "three\n");
    assert!(latest(&dir, &folder.join("missing")).unwrap().is_none());
    fs::remove_dir_all(&folder).unwrap();
}

/// The log page shows what it reads and can copy it: in the data folder of an elevated
/// program nothing is read through a link.
#[cfg(unix)]
#[test]
fn a_log_that_is_a_link_is_not_read() {
    let root = std::env::temp_dir().join(format!("ip-ui-logs-link-{}", std::process::id()));
    let data = root.join("data");
    fs::create_dir_all(data.join("logs")).unwrap();
    let secret = root.join("secret.txt");
    fs::write(&secret, "2024-12-24 10:00:00.000 +00:00 private\n").unwrap();
    std::os::unix::fs::symlink(&secret, data.join("logs/infopanel-1.log")).unwrap();
    let dir = DataDir::strict(&data);
    let shown = load(&dir, None);
    fs::remove_dir_all(&root).unwrap();
    assert!(!shown.text.contains("private"), "{}", shown.text);
    assert!(shown.text.contains("link"), "{}", shown.text);
}
