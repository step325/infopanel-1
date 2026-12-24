//! The table of a plugin through the whole program: from its host to the picture of the
//! profile. The nearest tests are those of `plugins.rs`, which draw an image of a plugin
//! and see its table only in the sensor tree, and those of `ip-render`, without a host.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;
mod plugin_bench;
mod windows_fake;

use std::time::{Duration, Instant};

use common::Scratch;
use ip_ui::Page;
use plugin_bench::{FakeSystem, alone, items, program, running};
use windows_fake::{Seen, Window, frame, play};

/// White text, one column of 80 pixels, at the corner of a black profile.
const TABLE: &str = "<DisplayItem xsi:type=\"TableSensorDisplayItem\"><Name>t</Name><X>0</X>\
    <Y>0</Y><Color>#FFFFFF</Color><SensorType>Plugin</SensorType><PluginSensorId>\
    /stopwatch/values/table</PluginSensorId><TableFormat>0:80</TableFormat></DisplayItem>";

/// Whether something is drawn in the lines `rows` of the column.
fn inked(seen: &Seen, rows: std::ops::Range<usize>) -> bool {
    let picture = seen.picture();
    let (data, stride) = (picture.data(), picture.stride());
    let lines = rows.map(|y| &data[y * stride..y * stride + 80 * 4]);
    let mut pixels = lines.flat_map(|line| line.as_chunks::<4>().0);
    pixels.any(|pixel| pixel[..3].iter().any(|&part| part > 100))
}

/// The header is the first line; only a table has a second one, with its cell.
fn second_line(window: &mut Window, seen: &Seen, wanted: bool) {
    let started = Instant::now();
    loop {
        frame(window);
        if inked(seen, 0..26) && inked(seen, 36..56) == wanted {
            return;
        }
        assert!(started.elapsed() < Duration::from_secs(20), "{wanted}");
    }
}

/// 03-23, 01-12: the header and the row of a plugin that runs; `Invalid sensor`, one line,
/// once it is switched off.
#[test]
fn the_table_of_a_plugin_is_drawn_on_the_profile() {
    let _turn = alone();
    let scratch = Scratch::new();
    let system = FakeSystem::new();
    let wiring = program(&scratch, &system, &["InfoPanel.StopWatch"]);
    items(&scratch, TABLE);
    play(&wiring, |window, seen| {
        seen.opened();
        running(window, "InfoPanel.StopWatch");
        second_line(window, seen, true);
        window.state_mut().state_mut().go_to(Page::Plugins);
        window.run_steps(2);
        egui_kittest::kittest::Queryable::get_by_label(window, "Enabled").click();
        second_line(window, seen, false);
    });
}
