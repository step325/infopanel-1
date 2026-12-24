//! When the `FPS` band is drawn. What it looks like is compared with the original in
//! `profile.rs`.

#![allow(clippy::unwrap_used)]

mod common;

use common::context;
use ip_eval::Locale;
use ip_model::Profile;
use ip_render::{Decorations, FpsReading, Renderer};
use ip_sensors::Snapshot;

fn profile(show_fps: bool) -> Profile {
    Profile {
        width: 100,
        height: 40,
        background_color: "#FF000000".to_owned(),
        show_fps,
        ..Profile::default()
    }
}

fn drawn(show_fps: bool, fps: Option<FpsReading>) -> Vec<u8> {
    let (snapshot, locale) = (Snapshot::default(), Locale::INVARIANT);
    let decorations = Decorations {
        fps,
        ..Decorations::default()
    };
    let context = context(&snapshot, &locale);
    let rendered = Renderer::new()
        .render_decorated(&profile(show_fps), &[], &context, &decorations)
        .unwrap();
    assert!(rendered.failures.is_empty(), "{:?}", rendered.failures);
    rendered.frame.data().to_vec()
}

#[test]
fn the_fps_band_needs_the_setting_of_the_profile_and_the_figures() {
    let figures = Some(FpsReading {
        frames_per_second: 30,
        frame_time_ms: 4,
    });
    let plain = drawn(false, None);
    assert_eq!(drawn(true, None), plain);
    assert_eq!(drawn(false, figures), plain);
    assert_ne!(drawn(true, figures), plain);
}

/// One drawing gives the frame of everybody else and that of a window, the same as two
/// drawings would, and the second only when the band shows.
#[test]
fn one_drawing_gives_the_clean_frame_and_the_frame_of_a_window() {
    let figures = Some(FpsReading {
        frames_per_second: 30,
        frame_time_ms: 4,
    });
    for (show_fps, fps) in [(true, figures), (false, figures), (true, None)] {
        let (snapshot, locale) = (Snapshot::default(), Locale::INVARIANT);
        let decorations = Decorations {
            fps,
            ..Decorations::default()
        };
        let (rendered, banded) = Renderer::new()
            .render_for_windows(
                &profile(show_fps),
                &[],
                &context(&snapshot, &locale),
                &decorations,
            )
            .unwrap();
        assert_eq!(rendered.frame.data(), drawn(show_fps, None));
        let banded = banded.map(|frame| frame.data().to_vec());
        let expected = (show_fps && fps.is_some()).then(|| drawn(show_fps, fps));
        assert_eq!(banded, expected, "{show_fps} {fps:?}");
    }
}
