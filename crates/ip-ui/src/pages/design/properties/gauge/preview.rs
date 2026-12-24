//! The animated preview of a gauge: its images forward and back, one every 100 ms
//! (`GaugeDisplayItem.DisplayImage`, `CustomProperties.xaml.cs:43-70`).

use std::time::Duration;

use eframe::egui::Ui;
use ip_model::{GaugeImage, GaugeItem};

use super::super::chart::At;
use super::super::thumbnail;
use crate::pages::Screen;
use crate::text::media as text;

const STEP: Duration = Duration::from_millis(100);
/// `Width` and `Height` of the preview.
const SIZE: [u32; 2] = [150, 150];

/// The image shown at the step `step` of `count`: 0 to the last and back.
fn ping_pong(step: u64, count: usize) -> usize {
    let last = count.saturating_sub(1) as u64;
    if last == 0 {
        return 0;
    }
    let at = step % (2 * last);
    at.min(2 * last - at) as usize
}

pub(super) fn show(ui: &mut Ui, screen: &mut Screen<'_>, at: At, item: &GaugeItem) {
    if item.images.is_empty() {
        return;
    }
    let step = (ui.input(|input| input.time) / STEP.as_secs_f64()) as u64;
    let source = match item.images.get(ping_pong(step, item.images.len())) {
        Some(GaugeImage::Image(it)) => thumbnail::of_image(&it.image),
        _ => None,
    };
    thumbnail::show(ui, screen, at, text::GAUGE_PREVIEW, source, SIZE);
    ui.ctx().request_repaint_after(STEP);
}

#[cfg(test)]
mod tests {
    use super::ping_pong;

    // Deduced from reading the getter of `DisplayImage`.
    #[test]
    fn the_images_go_forward_and_back() {
        let of = |count| {
            (0..8)
                .map(|step| ping_pong(step, count))
                .collect::<Vec<_>>()
        };
        assert_eq!(of(4), [0, 1, 2, 3, 2, 1, 0, 1]);
        assert_eq!(of(2), [0, 1, 0, 1, 0, 1, 0, 1]);
        assert_eq!(of(1), [0; 8]);
    }
}
