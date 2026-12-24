//! The volume of the elements from the drawing of the frames to the bar. No `ffmpeg` is
//! needed: the volumes are counted for a video that cannot be played too.

#![allow(clippy::unwrap_used)]

use std::time::Duration;

use ip_dotnet::{DateTimeValue, DayOfWeek};
use ip_eval::{Locale, TextContext};
use ip_model::{DisplayItem, ImageItem, Profile};
use ip_sensors::{History, Snapshot};

use crate::{ChartClock, FrameContext, Renderer};

const PATH: &str = "heard.mp4";
const MOMENT: DateTimeValue = DateTimeValue {
    year: 2026,
    month: 12,
    day: 24,
    hour: 12,
    minute: 0,
    second: 0,
    ticks: 0,
    day_of_week: DayOfWeek::Thursday,
    offset_minutes: 0,
};

fn draw(renderer: &mut Renderer, volume: i32, preview: bool) {
    let mut item = ImageItem::default();
    item.image.file_path = Some(PATH.to_owned());
    item.image.volume = volume;
    let (snapshot, locale) = (Snapshot::default(), Locale::INVARIANT);
    let history = History::new(Duration::MAX);
    let context = FrameContext {
        text: TextContext {
            snapshot: &snapshot,
            locale: &locale,
            now: MOMENT,
        },
        utc_millis: 0,
        scale: 1.0,
        charts: ChartClock {
            history: &history,
            now: Duration::ZERO,
            frame_rate: 15,
            preview,
        },
    };
    let items = [DisplayItem::Image(item)];
    renderer
        .render(&Profile::default(), &items, &context)
        .unwrap();
}

#[test]
fn the_volume_of_a_frame_counts_once_it_is_drawn_unless_it_is_a_preview() {
    let mut renderer = Renderer::new();
    renderer.set_ffmpeg_folders(Vec::new());
    let shown = |renderer: &Renderer| renderer.images.videos.volume_of(PATH);
    draw(&mut renderer, 80, false);
    assert_eq!(shown(&renderer), 80);
    draw(&mut renderer, 20, false);
    assert_eq!(shown(&renderer), 20);
    draw(&mut renderer, 90, true);
    assert_eq!(shown(&renderer), 20);
}
