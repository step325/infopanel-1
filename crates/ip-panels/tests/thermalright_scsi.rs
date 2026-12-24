//! SCSI blocks and sessions replayed against those of the original task and
//! `ScsiPanelDevice.cs`, observed by `tools/oracle/thermalright` through a
//! stand-in of kernel32. No test speaks SCSI yet.
#![cfg(feature = "thermalright")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod tr;

use ip_panels::thermalright::{Pixels, crc32, scsi_cdb};
use ip_panels::{PanelDriver, PanelError, PanelSession, PanelSettings};
use ip_transport::{Operation, TransportError};
use tr::{Bench, Case, cases, journal, raw_frame, scsi_disk};

const SCSI: &str = include_str!("data/thermalright/scsi_sessions.txt");
const BLOCKS: &str = include_str!("data/thermalright/scsi_blocks.txt");
const TIMED_OUT: TransportError = TransportError::Timeout { transferred: 0 };

fn send(bench: &Bench, session: &mut dyn PanelSession) -> Result<(), PanelError> {
    let description = session.description();
    let (width, height) = (description.width, description.height);
    let picture = raw_frame(width, height, Pixels::Rgb565BigEndian);
    session.send(&picture, bench.context())
}

fn commands(bench: &Bench) -> usize {
    let operations = bench.panel.operations().into_iter();
    operations
        .filter(|o| matches!(o, Operation::ScsiIn { .. } | Operation::ScsiOut { .. }))
        .count()
}

#[test]
fn the_crc_and_the_blocks_are_those_of_the_original() {
    // The known check value of the common CRC-32.
    assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
    let mut blocks = 0;
    for line in BLOCKS.lines().filter(|l| l.starts_with("cdb ")) {
        let fields: Vec<&str> = line.split(' ').collect();
        let command = u32::from_str_radix(fields[1], 16).unwrap();
        let block = scsi_cdb(command, fields[2].parse().unwrap());
        let block: String = block.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(block, fields[3], "{line}");
        blocks += 1;
    }
    assert_eq!(blocks, 8);
}

fn replay(case: &Case) {
    let bench = Bench::scsi();
    for reply in &case.replies {
        match reply.is_empty() {
            true => bench.panel.push_read_error(TIMED_OUT),
            false => bench.panel.push_read(reply),
        }
    }
    let mut session = bench.open().ok().unwrap();
    send(&bench, session.as_mut()).unwrap();
    assert_eq!(journal(&bench.panel), case.journal, "{}", case.name);
    let description = session.description();
    let bytes = (description.width * description.height * 2) as usize;
    assert_eq!(Some(bytes), case.data, "{}", case.name);
}

#[test]
fn sessions_match_the_original() {
    let all = cases(SCSI);
    let same = all.iter().filter(|c| c.name != "boot-always");
    let mut replayed = 0;
    for case in same {
        replay(case);
        replayed += 1;
    }
    assert_eq!(replayed, 9);
}

#[test]
fn a_panel_still_booting_is_left_for_the_next_opening() {
    // The original sends the init and pictures to it.
    let bench = Bench::scsi();
    for _ in 0..5 {
        bench
            .panel
            .push_read(&[0x64, 0, 0, 0, 0xa1, 0xa2, 0xa3, 0xa4]);
    }
    let error = PanelError::Handshake("the panel is still booting");
    let mut driver = bench.driver();
    let opened = driver.open(PanelSettings::default(), bench.context());
    assert_eq!(opened.err(), Some(error));
    // It was reached: the next opening does not wait the ten seconds.
    assert_eq!(driver.retry_delay(), None);
    assert_eq!(commands(&bench), 5);
    let waits = bench.clock.sleeps();
    assert!(waits.iter().all(|w| w.as_millis() == 3000), "{waits:?}");
}

#[test]
fn nothing_is_sent_to_a_disk_that_is_not_the_panel() {
    // Listed as the panel, but the number has passed to another disk.
    let bench = Bench::scsi();
    bench.panel.set_scsi_descriptor("WDC", "WD10");
    assert_eq!(bench.open().err(), Some(PanelError::NotFound));
    assert_eq!(commands(&bench), 0);
}

#[test]
fn the_panel_is_looked_for_again_when_its_disk_number_changes() {
    let bench = Bench::scsi();
    bench.enumerator.set_devices(vec![
        scsi_disk(tr::DISK_PATH, "WDC", "WD10"),
        scsi_disk("disk-3", "USBLCD", "USB PRC System"),
    ]);
    bench.opener.set_device("disk-3", bench.panel.clone());
    bench.panel.push_read(&[0x64]);
    drop(bench.open().ok().unwrap());
    assert_eq!(tr::opened_paths(&bench), ["disk-3"]);
}

#[test]
fn one_of_two_disks_alike_is_never_guessed() {
    let bench = Bench::scsi();
    bench.enumerator.set_devices(vec![
        scsi_disk("disk-2", "USBLCD", "USB PRC System"),
        scsi_disk("disk-3", "USBLCD", "USB PRC System"),
    ]);
    assert_eq!(bench.open().err(), Some(PanelError::NotFound));
}

#[test]
fn a_block_that_fails_ends_the_writing_on_that_disk() {
    // 320x320: four blocks of 204800 bytes.
    let failures = [
        (0, PanelError::Transport(TIMED_OUT)),
        (2, PanelError::Unfinished(73_728)),
    ];
    for (skip, expected) in failures {
        let bench = Bench::scsi();
        bench.panel.push_read(&[0x64]);
        let mut session = bench.open().ok().unwrap();
        bench.panel.fail_write(skip, TIMED_OUT);
        assert_eq!(send(&bench, session.as_mut()), Err(expected.clone()));
        let sent = commands(&bench);
        assert_eq!(send(&bench, session.as_mut()), Err(expected));
        session.close(&bench.context().farewell()).unwrap();
        assert_eq!(commands(&bench), sent);
    }
}

#[test]
fn a_failed_init_opens_nothing() {
    let bench = Bench::scsi();
    bench.panel.push_read(&[0x64]);
    bench.panel.fail_write(0, TIMED_OUT);
    let settings = PanelSettings::default();
    let mut driver = bench.driver();
    let error = driver.open(settings, bench.context()).err();
    assert_eq!(error, Some(PanelError::Transport(TIMED_OUT)));
    assert_eq!(commands(&bench), 2);
}
