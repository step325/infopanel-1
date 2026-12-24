//! Files built to end or to stall the program: each costs its own picture at most. It
//! gives an error or a picture within the time of the reader, the process that asked
//! stays up and does not grow, and the next picture is drawn.

#![allow(clippy::unwrap_used, clippy::print_stdout)]

mod cases;
mod common;

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use common::{SQUARE, assert_draws_again, document};
use ip_svg::{Reader, Request};

/// The reader as the program has it, with its own limit of time.
fn product() -> Reader {
    Reader::new(env!("CARGO_BIN_EXE_infopanel-svg").into())
}

/// Draws one file and checks that only its picture was lost, if anything was.
fn survived(name: &str, bytes: &[u8], asked: Request) {
    let started = Instant::now();
    let answer = product().draw(bytes, asked);
    let taken = started.elapsed();
    let outcome = match &answer {
        Ok(picture) => format!("picture of {} bytes", picture.pixels.len()),
        Err(reason) => reason.clone(),
    };
    println!("{name} ({} B): {outcome} in {taken:?}", bytes.len());
    // The limit of the reader is 5 s, after its turn: the rest is for a loaded machine.
    assert!(taken < Duration::from_secs(30), "{name}: {taken:?}");
    if let Err(reason) = answer {
        assert!(reason.starts_with("the SVG reader"), "{name}: {reason}");
    }
    assert_draws_again();
}

#[test]
fn hostile_files_cost_their_picture_at_most() {
    let cases = cases::all();
    // Kept for whoever wants to run the helper on them by hand.
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("hostile");
    fs::create_dir_all(&folder).unwrap();
    for (name, bytes) in &cases {
        fs::write(folder.join(format!("{name}.svg")), bytes).unwrap();
    }
    let asked = Request::Size(1920, 1080);
    let square = document(SQUARE);
    assert!(common::reader().draw(square.as_bytes(), asked).is_ok());
    #[cfg(target_os = "linux")]
    let before = common::peak();
    // Two at once, as many as the helpers have places.
    let next = AtomicUsize::new(0);
    thread::scope(|scope| {
        for _ in 0..2 {
            scope.spawn(|| {
                while let Some((name, bytes)) = cases.get(next.fetch_add(1, Ordering::Relaxed)) {
                    survived(name, bytes, asked);
                }
            });
        }
    });
    #[cfg(target_os = "linux")]
    {
        let grown = common::peak() - before;
        println!("this process grew by {grown} KiB");
        assert!(grown < 64 * 1024, "{grown} KiB");
    }
}
