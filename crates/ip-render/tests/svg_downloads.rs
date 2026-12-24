//! Downloaded SVG files wait for the helper in bounded memory, in a process of its own:
//! its peak memory is that of this test only. Those with no room to wait are dropped and
//! downloaded once more, so that the other downloads go on.

#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used, clippy::print_stdout)]

mod common;
mod image_common;

use std::fs;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use image_common::shell::{folder, helper};
use image_common::{Studio, web_image};
use ip_model::DisplayItem;
use ip_render::Network;

const FILE: usize = 4 << 20;
const ADDRESSES: usize = 100;

/// Peak resident memory of this process, in KiB.
fn peak() -> u64 {
    let status = fs::read_to_string("/proc/self/status").unwrap();
    let line = status.lines().find(|line| line.starts_with("VmHWM:"));
    let number = line.unwrap().split_whitespace().nth(1);
    number.unwrap().parse().unwrap()
}

/// Answers every address with an SVG of [`FILE`] bytes, and counts.
#[derive(Default)]
struct Endless(AtomicUsize);

impl Network for Endless {
    fn get(&self, _: &str) -> Result<Vec<u8>, String> {
        self.0.fetch_add(1, Ordering::SeqCst);
        let mut svg = b"<svg>".to_vec();
        svg.resize(FILE, b' ');
        Ok(svg)
    }
}

/// Waits until no download has started for a second.
fn settled_downloads(web: &Endless) -> usize {
    let started = Instant::now();
    let mut seen = (0, Instant::now());
    while seen.1.elapsed() < Duration::from_secs(1) && started.elapsed() < Duration::from_secs(4) {
        let calls = web.0.load(Ordering::SeqCst);
        if calls != seen.0 || calls == 0 {
            seen = (calls, Instant::now());
        }
        thread::sleep(Duration::from_millis(10));
    }
    seen.0
}

#[test]
fn files_behind_the_helper_stay_bounded() {
    let (program, _) = helper(
        "behind",
        "i=0\nwhile [ ! -e \"$MARK\" ] && [ $i -lt 1000 ]; do sleep 0.01; i=$((i + 1)); done\n\
         cat > /dev/null\nmeasured",
    );
    let web = Arc::new(Endless::default());
    let mut studio = Studio::without_svg_reader();
    studio.renderer.set_svg_reader(program);
    studio.renderer.set_network(web.clone());
    let items: Vec<DisplayItem> = (0..ADDRESSES)
        .map(|i| DisplayItem::Image(web_image(&format!("http://example.test/{i}"))))
        .collect();
    let before = peak();
    studio.draw(&items);
    let downloaded = settled_downloads(&web);
    let grown = peak() - before;
    println!("{downloaded} downloads, grew by {grown} KiB");
    // 32 MiB wait, 4 threads of the web hold a file each; the others are downloaded
    // once and dropped: none again while nothing is given back.
    assert_eq!(downloaded, ADDRESSES);
    assert!(grown < 200 * 1024, "{grown} KiB");
    fs::write(folder().join("behind.mark"), "").unwrap();
    // The others follow, frame after frame.
    let started = Instant::now();
    while !studio.renderer.wait_for_images(Duration::from_millis(50)) {
        assert!(started.elapsed() < Duration::from_secs(60));
        studio.draw(&items);
    }
    // Twice at most: once more for each that was dropped.
    let calls = web.0.load(Ordering::SeqCst);
    println!("{calls} downloads in all");
    assert!((ADDRESSES..=2 * ADDRESSES).contains(&calls), "{calls}");
}
