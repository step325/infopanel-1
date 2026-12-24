//! No more than two helpers run at once, whatever the number of files asked for. The
//! fake helper is a shell script that notes how many of its kind are running.

#![cfg(unix)]
#![allow(clippy::unwrap_used)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

use ip_svg::Reader;

#[test]
fn a_third_reader_waits_its_turn_without_spending_its_time() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("turns");
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(folder.join("running")).unwrap();
    let script = format!(
        "#!/bin/sh\ncd '{}'\n: > running/$$\nls running | wc -l >> seen\nsleep 0.6\n\
         rm running/$$\nprintf 'ok 1 1 1 1 6\\n<svg/>'",
        folder.display()
    );
    let program = folder.join("slow");
    fs::write(&program, script).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();

    // The last two wait 1.2 s for a turn: more than the time each read is given.
    let reader = Reader::new(program).with_limit(Duration::from_millis(1100));
    let answers: Vec<_> = thread::scope(|scope| {
        let reads: Vec<_> = (0..6)
            .map(|_| scope.spawn(|| reader.read(b"<svg/>")))
            .collect();
        reads.into_iter().map(|read| read.join().unwrap()).collect()
    });
    for answer in &answers {
        assert!(answer.is_ok(), "{answer:?}");
    }
    let seen = fs::read_to_string(folder.join("seen")).unwrap();
    let counts: Vec<usize> = seen
        .lines()
        .map(|line| line.trim().parse().unwrap())
        .collect();
    assert_eq!(counts.len(), 6, "{counts:?}");
    assert_eq!(counts.iter().max(), Some(&2), "{counts:?}");

    // A read that fails gives its turn back too.
    let absent = Reader::new(folder.join("absent"));
    for _ in 0..3 {
        assert!(absent.read(b"<svg/>").is_err());
    }
    assert!(reader.read(b"<svg/>").is_ok());
}
