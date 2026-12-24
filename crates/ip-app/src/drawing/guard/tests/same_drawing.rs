//! What gives a profile that was given up new tries.

use std::sync::Arc;

use ip_model::{DisplayItem, Guid, Profile, TargetWindow};

use super::super::{IN_A_ROW, Panics, SameDrawing};
use super::{at, drawn, fail};
use crate::scenes::Scene;

fn scene(change: impl FnOnce(&mut Profile), items: &Arc<[DisplayItem]>) -> Arc<Scene> {
    let mut profile = Profile::default();
    change(&mut profile);
    let items = Arc::clone(items);
    Arc::new(Scene { profile, items })
}

#[test]
fn moving_the_window_gives_no_new_tries_and_a_real_change_does() {
    let items: Arc<[DisplayItem]> = Vec::new().into();
    let first = scene(|_| {}, &items);
    let mut panics = Panics::default();
    for _ in 0..IN_A_ROW {
        fail(&mut panics, &first, at(0));
    }
    let moved = scene(
        |profile| {
            (profile.window_x, profile.window_y) = (40, 50);
            profile.target_window = Some(TargetWindow::default());
        },
        &items,
    );
    assert!(!drawn(&mut panics, &moved, at(1)));
    let resized = scene(|profile| profile.width += 1, &items);
    assert!(drawn(&mut panics, &resized, at(2)));
}

/// A change to any field but those of the place of the window gives new tries.
#[test]
fn every_other_field_of_the_profile_is_part_of_the_drawing() {
    let changes: [fn(&mut Profile); 18] = [
        |p| p.guid = Guid::from_bytes([9; 16]),
        |p| p.name.push('x'),
        |p| p.width += 1,
        |p| p.height += 1,
        |p| p.drag = !p.drag,
        |p| p.background_color.push('0'),
        |p| p.active = !p.active,
        |p| p.topmost = !p.topmost,
        |p| p.font.push('x'),
        |p| p.font_size += 1,
        |p| p.color.push('0'),
        |p| p.resize = !p.resize,
        |p| p.strict_window_matching = !p.strict_window_matching,
        |p| p.trigger_process_names = Some("a".to_owned()),
        |p| p.is_selected = !p.is_selected,
        |p| p.show_fps = !p.show_fps,
        |p| p.open_gl = !p.open_gl,
        |p| p.font_scale += 1.0,
    ];
    let items: Arc<[DisplayItem]> = Vec::new().into();
    let first = scene(|_| {}, &items);
    for (number, change) in changes.into_iter().enumerate() {
        assert!(!first.same_drawing(&scene(change, &items)), "{number}");
    }
}

#[test]
fn a_scale_that_is_not_a_number_is_the_same_drawing_as_itself() {
    let items: Arc<[DisplayItem]> = Vec::new().into();
    let first = scene(|profile| profile.font_scale = f32::NAN, &items);
    assert!(first.same_drawing(&first));
    let moved = scene(
        |profile| (profile.font_scale, profile.window_x) = (f32::NAN, 40),
        &items,
    );
    assert!(first.same_drawing(&moved));
    assert!(!first.same_drawing(&scene(|_| {}, &items)));
}
