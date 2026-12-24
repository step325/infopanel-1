//! LY and LY1 sessions replayed against those of the original device task,
//! observed by `tools/oracle/thermalright`. The nearest, `thermalright_chizhu.rs`,
//! replays another protocol with another opening.
#![cfg(feature = "thermalright")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod tr;

use std::time::Duration;

use ip_panels::thermalright::{LyChip, ly_init, ly_message};
use tr::{Bench, Case, cases, fitting, journal, pattern};

const LY: &str = include_str!("data/thermalright/ly_sessions.txt");

/// How many pictures the original sent in a session.
fn pictures(case: &Case) -> usize {
    match case.name.ends_with("no-ack") {
        true => 5,
        false => 1,
    }
}

fn replay(case: &Case) {
    let bench = Bench::bulk(&case.saved);
    for reply in &case.replies {
        bench.panel.push_read(reply);
    }
    bench.encoder.sized(case.data.unwrap());
    let mut driver = bench.driver();
    let settings = ip_panels::PanelSettings::default();
    let mut session = ip_panels::PanelDriver::open(&mut driver, settings, bench.context())
        .ok()
        .unwrap();
    let identity = driver.identity().get().unwrap();
    let mut last = Ok(());
    for _ in 0..pictures(case) {
        let picture = fitting(session.as_ref(), [18, 52, 86]);
        last = session.send(&picture, bench.context());
    }
    assert_eq!(last.is_err(), pictures(case) == 5, "{}", case.name);
    assert_eq!(journal(&bench.panel), case.journal, "{}", case.name);

    let description = session.description();
    let name = format!(
        "Thermalright {} ({}x{})",
        identity.model.name, description.width, description.height
    );
    let serial = identity.serial_number.unwrap_or_default();
    let seen = [identity.model.enum_name, &name, &serial];
    assert_eq!(seen[..], case.result[..3], "{}", case.name);
}

#[test]
fn sessions_match_the_original() {
    let all = cases(LY);
    assert_eq!(all.len(), 37);
    all.iter().for_each(replay);
}

#[test]
fn the_init_of_each_chip_and_the_waits_around_it() {
    assert_eq!(ly_init(LyChip::Ly).len(), 2048);
    assert_eq!(ly_init(LyChip::Ly1).len(), 512);
    assert_eq!(ly_init(LyChip::Ly)[..9], [2, 0xff, 0, 0, 0, 0, 0, 0, 1]);
    assert!(ly_init(LyChip::Ly1)[9..].iter().all(|&b| b == 0));

    // 50 ms before the init of the LY, none before that of the LY1; 200 ms
    // from the init, and 100 more before the first picture. Silent, the read
    // has used its 10 s and the 200 ms are long past.
    let millis = Duration::from_millis;
    let ly = Bench::bulk("TrofeoVision916");
    drop(ly.open().ok().unwrap());
    assert_eq!(ly.clock.sleeps(), [millis(50), millis(100)]);
    let ly1 = Bench::bulk("TrofeoVision916LY1");
    ly1.panel.push_read(&[3]);
    drop(ly1.open().ok().unwrap());
    assert_eq!(ly1.clock.sleeps(), [millis(200), millis(100)]);
}

#[test]
fn the_packets_count_the_true_blocks_and_only_the_ly_pads_to_four() {
    let message = ly_message(LyChip::Ly, &pattern(1000));
    assert_eq!(message.len(), 2048);
    let header = |at: usize| &message[at * 512..at * 512 + 16];
    assert_eq!(
        header(2),
        [1, 0xff, 0xe8, 3, 0, 0, 8, 0, 1, 3, 0, 2, 0, 0, 0, 0]
    );
    assert!(message[3 * 512..].iter().all(|&b| b == 0));
    assert_eq!(ly_message(LyChip::Ly1, &pattern(1000)).len(), 1536);
    assert_eq!(ly_message(LyChip::Ly1, &pattern(992)).len(), 1024);
    for (length, chunks) in [(0, 0), (1, 1), (496, 1), (497, 2), (1984, 4), (1985, 5)] {
        let data = pattern(length);
        let ly1 = ly_message(LyChip::Ly1, &data);
        assert_eq!(ly1.len(), chunks * 512, "{length}");
        assert_eq!(
            ly_message(LyChip::Ly, &data).len(),
            chunks.div_ceil(4) * 2048
        );
        let back: Vec<u8> = ly1
            .chunks(512)
            .flat_map(|p| p[16..16 + usize::from(u16::from_le_bytes([p[6], p[7]]))].to_vec())
            .collect();
        assert_eq!(back, data, "{length}");
    }
}
