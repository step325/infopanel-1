//! Commands, envelope and replies against the original C# classes.

#![cfg(feature = "jpeg-serial")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod js;

use ip_panels::jpeg_serial::{
    Ds916Identity, JpegSerialModel, jl_command, jl_envelope, parse_ds916_identity, parse_jl_info,
};

fn lines(start: &'static str) -> impl Iterator<Item = &'static str> {
    let file = include_str!("data/jpeg_serial/protocol.txt").lines();
    file.filter_map(move |line| line.strip_prefix(start))
}

fn unhex(text: &str) -> Vec<u8> {
    let text = if text == "-" { "" } else { text };
    let pairs = (0..text.len() / 2).map(|at| &text[at * 2..at * 2 + 2]);
    pairs
        .map(|pair| u8::from_str_radix(pair, 16).unwrap())
        .collect()
}

#[test]
fn the_commands_of_the_jl_are_those_of_the_c_sharp() {
    let mut seen = 0;
    for line in lines("command ") {
        let fields: Vec<&str> = line.split(' ').collect();
        let command = jl_command(fields[0].parse().unwrap(), &unhex(fields[1]));
        assert_eq!(command, unhex(fields[2]), "{line}");
        seen += 1;
    }
    assert_eq!(seen, 6);
}

#[test]
fn the_keep_alive_sums_to_0x117_and_not_to_what_the_document_says() {
    // `JL-PROTOCOL.md:144` says `11 01`; the code gives `17 01`.
    assert_eq!(jl_command(0x11, &[]), [0x55, 0xaa, 7, 0, 0x11, 0x17, 1]);
}

/// The envelope the oracle wrote for a JPEG of `length` bytes.
fn observed_envelope(length: usize) -> String {
    let start = format!("envelope {length}");
    let file = include_str!("data/jpeg_serial/protocol.txt").lines();
    let mut after = file.skip_while(|line| *line != start).skip(2);
    after.next().unwrap().to_owned()
}

#[test]
fn the_envelope_carries_the_length_and_the_sum_of_both() {
    let pictures = [
        vec![0xff, 0xd8, 0xff, 0xd9],
        vec![0xff; 1000],
        js::pattern(70000),
    ];
    for jpeg in pictures {
        let envelope = js::journal_line(&jl_envelope(&jpeg).unwrap());
        assert_eq!(envelope, observed_envelope(jpeg.len()));
    }
}

#[test]
fn the_reply_of_get_device_info_is_read_as_the_c_sharp_reads_it() {
    for line in lines("info ") {
        let fields: Vec<&str> = line.splitn(3, ' ').collect();
        let (name, frame, seen) = (fields[0], unhex(fields[1]), fields[2]);
        // Only a well formed frame carries a payload to parse; the reading of
        // the others is in the sessions.
        if frame.len() < 7 || frame[..2] != [0x55, 0xaa] || name == "textangle" {
            continue;
        }
        let payload = &frame[5..frame.len() - 2];
        let parsed = parse_jl_info(payload).map(|info| {
            let text = |field: Option<String>| field.unwrap_or_default();
            format!(
                "{};{};{};{};{};{}",
                info.status,
                info.width,
                info.height,
                text(info.model),
                text(info.uid),
                text(info.version)
            )
        });
        assert_eq!(parsed.unwrap_or_else(|| "-".to_owned()), seen, "{name}");
    }
}

#[test]
fn an_angle_that_is_text_is_not_a_reason_to_refuse_the_panel() {
    // The C# fails the whole reading; the analysis (§3.5) asks not to.
    let info = parse_jl_info(br#"{"status":200,"angle":"0"}"#).unwrap();
    assert_eq!(info.status, 200);
}

#[test]
fn the_identity_of_a_ds916_is_read_as_the_c_sharp_reads_it() {
    let mut seen = 0;
    for line in lines("identity ") {
        let (raw, wanted) = line.split_once(' ').unwrap();
        let parsed = parse_ds916_identity(&unhex(raw)).map(|id: Ds916Identity| {
            format!("{};{};{};{}", id.model, id.width, id.height, id.serial)
        });
        assert_eq!(parsed.unwrap_or_else(|| "-".to_owned()), wanted, "{raw}");
        seen += 1;
    }
    assert_eq!(seen, 11);
}

#[test]
fn the_models_are_those_of_the_two_databases() {
    let facts = |model: JpegSerialModel| {
        let usb = model.usb_id();
        (
            model.enum_name(),
            model.size(),
            (usb.vendor, usb.product),
            model.max_jpeg_bytes(),
            model.default_fps(),
        )
    };
    let wanted = [
        ("DS916", (462, 1920), (0x33c3, 0xf101), 262_144, 25),
        ("ChillArc360", (480, 960), (0x33c3, 0x7788), 81_920, 30),
        ("StripDisplay", (1920, 462), (0x33c3, 0x7788), 81_920, 60),
    ];
    assert_eq!(JpegSerialModel::ALL.map(facts), wanted);
    for model in JpegSerialModel::ALL {
        assert_eq!(
            JpegSerialModel::from_enum_name(model.enum_name()),
            Some(model)
        );
    }
}
