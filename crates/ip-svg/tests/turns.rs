//! No more than two helpers run at once, whatever the number of files asked for, and a
//! file is read only once it has its place. The fake helper is a shell script that notes
//! how many of its kind are running.

#![cfg(unix)]
#![allow(clippy::unwrap_used)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

use ip_svg::{Reader, Request};

#[test]
fn a_third_reader_waits_its_turn_without_spending_its_time() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("turns");
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(folder.join("running")).unwrap();
    let script = format!(
        "#!/bin/sh\ncd '{}'\n: > running/$$\nls running | wc -l >> seen\nsleep 1\n\
         rm running/$$\nprintf 'ok 1 1 1 1 0 0 0 0\\n1234'",
        folder.display()
    );
    let program = folder.join("slow");
    fs::write(&program, script).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();

    // The last two wait 2 s for a turn: more than the time each is given.
    let reader = Reader::new(program).with_limit(Duration::from_millis(1900));
    let answers: Vec<_> = thread::scope(|scope| {
        let reads: Vec<_> = (0..6)
            .map(|_| {
                scope.spawn(|| {
                    let source = || {
                        // With this one holding a place, one other at most is running.
                        let others = fs::read_dir(folder.join("running")).unwrap().count();
                        assert!(others <= 1, "read before its turn: {others} running");
                        Ok(b"<svg/>".to_vec())
                    };
                    reader.draw_from(source, Request::Natural)
                })
            })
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

    // A read that fails gives its turn back too, and so does a source that fails.
    let absent = Reader::new(folder.join("absent"));
    for _ in 0..3 {
        assert!(absent.draw(b"<svg/>", Request::Natural).is_err());
        let source = || Err::<Vec<u8>, _>("unreadable".to_owned());
        let failed = reader.draw_from(source, Request::Natural);
        assert_eq!(failed.map(|_| ()), Err("unreadable".to_owned()));
    }
    assert!(reader.draw(b"<svg/>", Request::Natural).is_ok());
}
