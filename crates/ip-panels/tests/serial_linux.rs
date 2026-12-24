//! The differences of the Linux port (`TuringSmartScreenLib`), each one an
//! option. Deduced from its source; no panel was tried.
#![cfg(feature = "turing-serial")]
#![allow(clippy::unwrap_used, reason = "helpers of the tests")]

mod serial_bench;

use ip_panels::turing_serial::{SerialVariant, TuringSerialDriver, TuringSerialModel};
use ip_panels::{PanelError, PanelSession};
use ip_transport::{Operation, SerialSettings, TransportError};
use serial_bench::{Bench, black, writes};

const C: TuringSerialModel = TuringSerialModel::Rev5Inch;
const E: TuringSerialModel = TuringSerialModel::Rev8Inch;

fn open(bench: &Bench, variant: SerialVariant) -> Result<Box<dyn PanelSession>, PanelError> {
    let driver: TuringSerialDriver = bench.driver().with_variant(variant);
    bench.open_with(driver)
}

fn linux(bench: &Bench, hello: &str) -> Result<Box<dyn PanelSession>, PanelError> {
    bench.greet(hello);
    open(bench, SerialVariant::LINUX)
}

#[test]
fn windows_is_the_default() {
    assert_eq!(SerialVariant::default(), SerialVariant::WINDOWS);
}

#[test]
fn revision_a_raises_the_control_lines() {
    let bench = Bench::new(TuringSerialModel::Turing35);
    open(&bench, SerialVariant::LINUX).ok().unwrap();
    let expected = SerialSettings::new(115_200).with_dtr_rts();
    assert_eq!(bench.opener.openings()[0].settings, Some(expected));
}

#[test]
fn a_greeting_must_have_the_whole_length() {
    // Twenty-two characters and the NUL are the 23 bytes of revision C.
    assert!(linux(&Bench::new(C), "chs_5inch.dev1_rom1.87").is_ok());
    let short = linux(&Bench::new(C), "chs_5inch").err();
    assert!(matches!(short, Some(PanelError::Handshake(_))), "{short:?}");
}

#[test]
fn revision_e_takes_only_the_two_wide_panels() {
    assert!(linux(&Bench::new(E), "chs_88inch.dev1_rom1.88").is_ok());
    assert!(linux(&Bench::new(E), "chs_113inch.dev1_rom1.8").is_ok());
    let round = linux(&Bench::new(E), "chs_21inch.dev1_rom1.00").err();
    assert!(matches!(round, Some(PanelError::Handshake(_))), "{round:?}");
}

#[test]
fn revision_e_waits_five_seconds_and_empties_its_buffers_on_closing() {
    let bench = Bench::new(E);
    let session = linux(&bench, "chs_88inch.dev1_rom1.88").ok().unwrap();
    session.close(&bench.context().farewell()).unwrap();
    let records = bench.port.records();
    let reads = records
        .iter()
        .filter(|r| matches!(r.operation, Operation::SerialRead { .. }));
    assert!(
        reads
            .into_iter()
            .all(|r| r.timeout.unwrap().as_millis() == 5000)
    );
    let last: Vec<Operation> = records
        .iter()
        .rev()
        .take(3)
        .map(|r| r.operation.clone())
        .collect();
    assert_eq!(
        last[1..],
        [Operation::DiscardOutput, Operation::DiscardInput]
    );
}

// The bytes are those of Windows; only the size of the writes changes.
#[test]
fn blocks_are_grouped_in_writes_of_at_most_64_kib() {
    let sent = |variant: SerialVariant| {
        let bench = Bench::new(C);
        bench.greet("chs_5inch.dev1_rom1.87");
        let mut session = open(&bench, variant).ok().unwrap();
        session.send(&black(800, 480), bench.context()).unwrap();
        writes(&bench.port)
    };
    let windows = sent(SerialVariant::WINDOWS);
    let grouped = sent(SerialVariant {
        grouped_blocks: true,
        ..SerialVariant::WINDOWS
    });
    assert_eq!(grouped.concat(), windows.concat());
    assert!(windows.iter().all(|write| write.len() == 250));
    assert_eq!(grouped.iter().map(Vec::len).max(), Some(262 * 250));
    assert!(grouped.len() < 40, "{}", grouped.len());
}

#[test]
fn the_round_panel_takes_whole_pictures_of_its_true_size() {
    let bench = Bench::new(TuringSerialModel::Rev2Inch);
    bench.greet("chs_88inch.dev1_rom1.88");
    let variant = SerialVariant {
        true_round_size: true,
        ..SerialVariant::WINDOWS
    };
    let mut session = open(&bench, variant).ok().unwrap();
    let before = writes(&bench.port).len();
    bench
        .port
        .push_read_error(TransportError::Timeout { transferred: 0 });
    session.send(&black(480, 480), bench.context()).unwrap();
    let sent = writes(&bench.port).split_off(before);
    // 480 x 480 x 4 bytes, announced after the start block.
    assert_eq!(sent[1][..7], [0xc8, 0xef, 0x69, 0x00, 0x0e, 0x10, 0x00]);
    assert_eq!(sent.len(), 1 + 1 + (480 * 480 * 4usize).div_ceil(249) + 2);
}
