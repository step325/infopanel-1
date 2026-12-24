//! EDID, choice of the mode and which panel a bridge drives.

#![cfg(feature = "ms9132")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod ms9;

use ip_panels::ms9132::{EdidFamily, Mode, Ms9132Kind, choose_mode, family, parse_edid, vic_for};
use ms9::edid;

/// What the C# read of each block of the oracle: size and name.
fn observed() -> Vec<(String, String, String)> {
    let lines = include_str!("data/ms9132/edid.txt").lines();
    lines
        .filter_map(|line| line.strip_prefix("edid "))
        .map(|line| {
            let mut fields = line.splitn(4, ' ');
            let name = fields.next().unwrap().to_owned();
            let _block = fields.next().unwrap();
            let size = fields.next().unwrap().to_owned();
            (name, size, fields.next().unwrap().to_owned())
        })
        .collect()
}

fn size_text(size: Option<(u32, u32)>) -> String {
    size.map_or_else(|| "-".to_owned(), |(w, h)| format!("{w}x{h}"))
}

#[test]
fn the_size_and_name_are_those_the_oracle_read() {
    for (block, size, name) in observed() {
        let parsed = parse_edid(&edid(&block));
        let parsed_size = parsed.as_ref().and_then(|edid| edid.size);
        // Heights of 1280 (read as 256) and 1600 are the differences: the
        // mask of the C#, asserted below.
        if block != "tall" && block != "odd" {
            assert_eq!(size_text(parsed_size), size, "{block}");
        }
        let parsed_name = parsed.and_then(|edid| edid.name).unwrap_or_default();
        assert_eq!(format!("[{parsed_name}]"), name, "{block}");
    }
}

#[test]
fn a_height_of_1600_is_not_read_as_576() {
    assert_eq!(
        parse_edid(&edid("odd")).unwrap().size,
        Some((800, 1280)),
        "read as 800x256 by the C#, observed"
    );
    let seen = observed();
    let tall = seen.iter().find(|(block, _, _)| block == "tall").unwrap();
    assert_eq!(tall.1, "600x576", "the defect of the C#, observed");
    let parsed = parse_edid(&edid("tall")).unwrap();
    assert_eq!(parsed.size, Some((600, 1600)));
    let mode = choose_mode(Ms9132Kind::Ds339, parsed.size);
    assert_eq!(
        mode,
        Mode {
            width: 600,
            height: 1600,
            vic: 177
        }
    );
}

#[test]
fn the_mode_indexes_are_those_of_the_c_sharp() {
    let lines = include_str!("data/ms9132/edid.txt").lines();
    for line in lines.filter_map(|line| line.strip_prefix("vic ")) {
        let (size, vic) = line.split_once(' ').unwrap();
        let (width, height) = size.split_once('x').unwrap();
        let found = vic_for(width.parse().unwrap(), height.parse().unwrap());
        // 600x576 is not a mode: it is what the defect reads for 600x1600.
        assert_eq!(found, vic.parse().ok(), "{size}");
    }
}

#[test]
fn a_size_without_a_mode_leaves_the_ds339_its_own() {
    // Deduced from `JonsboPanelDeviceTask.cs:320-343`.
    let own = Mode {
        width: 376,
        height: 960,
        vic: 171,
    };
    for size in [None, Some((800, 1280)), Some((0, 0))] {
        assert_eq!(choose_mode(Ms9132Kind::Ds339, size), own);
    }
}

#[test]
fn the_vmax_is_driven_at_320_by_960_whatever_its_edid_says() {
    let own = Mode {
        width: 320,
        height: 960,
        vic: 178,
    };
    for size in [None, Some((376, 960)), Some((600, 1600))] {
        assert_eq!(choose_mode(Ms9132Kind::Vmax46, size), own);
    }
}

#[test]
fn the_edid_tells_which_panel_a_bridge_drives() {
    // The rule of the Linux port (`VmaxPanelHelper.cs:54-109`).
    assert_eq!(family((376, 960)), EdidFamily::Ds339);
    assert_eq!(family((320, 240)), EdidFamily::ValkyrieV360);
    assert_eq!(family((320, 960)), EdidFamily::Vmax);
    assert_eq!(family((600, 1600)), EdidFamily::Vmax);
}

#[test]
fn a_block_that_is_not_an_edid_or_is_short_is_not_read() {
    assert!(parse_edid(&edid("zeros")).is_none());
    assert!(parse_edid(&edid("ds339")[..100]).is_none());
    assert_eq!(parse_edid(&edid("nosize")).unwrap().size, None);
}
