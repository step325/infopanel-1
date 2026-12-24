//! What the editor draws over the picture (`PanelDraw.cs`, `Run`), read from the shapes
//! of a frame. Nearest: `design_canvas.rs`, which looks at what the pointer does.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::epaint::ColorMode;
use eframe::egui::{Color32, Modifiers, Pos2, Shape, pos2};
use egui_kittest::kittest::Queryable;
use ip_model::DisplayItem;

const SELECTED: Color32 = Color32::from_rgb(0, 255, 0);
const GRID: Color32 = Color32::from_rgb(0x12, 0x34, 0x56);
const TARGET: Color32 = Color32::from_rgb(255, 165, 0);

fn opened(dir: &TempDir, items: Vec<DisplayItem>, selected_color: &str) -> Ui {
    let mut state = design_state(dir, items);
    let editor = &mut state.settings.editor;
    editor.selected_item_color = selected_color.to_owned();
    editor.grid_lines_color = "#123456".to_owned();
    editor.grid_lines_spacing = 100.0;
    editor.show_grid_lines = true;
    let mut ui = design_on(state);
    click(&mut ui, "100%");
    ui
}

/// Points as pixels of the profile.
fn on_profile(ui: &Ui, at: Pos2) -> (f32, f32) {
    let origin = ui.get_by_label("Canvas").rect().min;
    ((at.x - origin.x).round(), (at.y - origin.y).round())
}

/// The corners of every closed line of a color.
fn outlines(ui: &Ui, color: Color32) -> Vec<Vec<(f32, f32)>> {
    let corners = |shape: &Shape| match shape {
        Shape::Path(path) if path.closed && path.stroke.color == ColorMode::Solid(color) => {
            Some(path.points.iter().map(|at| on_profile(ui, *at)).collect())
        }
        _ => None,
    };
    drawn(ui).iter().filter_map(corners).collect()
}

/// The boxes of the selection, waiting for the moment they are lit.
fn boxes(ui: &mut Ui) -> Vec<Vec<(f32, f32)>> {
    for _ in 0..8 {
        let found = outlines(ui, SELECTED);
        if !found.is_empty() {
            return found;
        }
        ui.step();
    }
    Vec::new()
}

/// The x of the upright lines of the grid and the y of the level ones.
fn grid(ui: &Ui) -> (Vec<f32>, Vec<f32>) {
    let (mut upright, mut level) = (Vec::new(), Vec::new());
    for shape in drawn(ui) {
        if let Shape::LineSegment { points, stroke } = shape
            && stroke.color == GRID
        {
            let origin = ui.get_by_label("Canvas").rect().min;
            if points[0].x == points[1].x {
                upright.push(points[0].x - origin.x);
            } else {
                level.push(points[0].y - origin.y);
            }
        }
    }
    (upright, level)
}

/// The middle of every handle, in pixels of the profile.
fn handles(ui: &Ui) -> Vec<(f32, f32)> {
    let middle = |shape: &Shape| match shape {
        Shape::Rect(square) if square.fill == Color32::WHITE && square.rect.width() == 8.0 => {
            Some(on_profile(ui, square.rect.center()))
        }
        _ => None,
    };
    drawn(ui).iter().filter_map(middle).collect()
}

#[test]
fn the_grid_starts_one_space_in_and_only_with_a_selection() {
    let dir = TempDir::new();
    let mut ui = opened(&dir, vec![text_at("a", 0, 0)], "#FF00FF00");
    assert_eq!(grid(&ui), (Vec::new(), Vec::new()));
    click_row(&mut ui, "a", Modifiers::NONE);
    let (upright, level) = grid(&ui);
    assert_eq!(upright, [100.5, 200.5, 300.5, 400.5, 500.5]);
    assert_eq!(level, [100.5, 200.5, 300.5]);
    ui.state_mut().state_mut().settings.editor.show_grid_lines = false;
    ui.run();
    assert_eq!(grid(&ui), (Vec::new(), Vec::new()));
}

#[test]
fn the_box_of_a_selected_item_is_turned_with_it() {
    let dir = TempDir::new();
    let mut turned = text_at("a", 100, 100);
    if let DisplayItem::Text(text) = &mut turned {
        text.base.rotation = 90;
    }
    let mut ui = opened(&dir, vec![turned], "#FF00FF00");
    assert!(boxes(&mut ui).is_empty(), "nothing selected");
    click_row(&mut ui, "a", Modifiers::NONE);
    // 100 by 20 around (150, 110), a quarter turn.
    let around = [(160.0, 60.0), (160.0, 160.0), (140.0, 160.0), (140.0, 60.0)];
    assert_eq!(boxes(&mut ui), [around.to_vec()]);
}

#[test]
fn a_hidden_item_has_no_box() {
    let dir = TempDir::new();
    let mut ui = opened(&dir, vec![text_at("a", 0, 0)], "#FF00FF00");
    click_row(&mut ui, "a", Modifiers::NONE);
    assert_eq!(boxes(&mut ui).len(), 1);
    click(&mut ui, "Visible a");
    assert!(boxes(&mut ui).is_empty());
    assert_eq!(selected(&ui), ["a"], "still selected");
    assert_eq!(grid(&ui), (Vec::new(), Vec::new()));
}

/// Nearest: `a_hidden_item_has_no_box`, whose list has no group: what a hidden group
/// holds stays selected and is not drawn (`PanelDraw.cs:45,210`).
#[test]
fn a_hidden_group_leaves_no_grid() {
    let dir = TempDir::new();
    let items = vec![group("G", vec![shape_at("in", 200, 200)])];
    let mut ui = opened(&dir, items, "#FF00FF00");
    click_row(&mut ui, "G", Modifiers::NONE);
    assert!(!grid(&ui).0.is_empty());
    click(&mut ui, "Visible G");
    assert_eq!(grid(&ui), (Vec::new(), Vec::new()));
}

/// 600 ms lit and 400 dark.
#[test]
fn the_box_of_the_selection_blinks() {
    let dir = TempDir::new();
    let mut ui = opened(&dir, vec![text_at("a", 0, 0)], "#FF00FF00");
    click_row(&mut ui, "a", Modifiers::NONE);
    // Frames of a quarter of a second, over two seconds.
    let lit = (0..8)
        .filter(|_| {
            ui.step();
            !outlines(&ui, SELECTED).is_empty()
        })
        .count();
    assert!((4..8).contains(&lit), "{lit}");
}

/// As the original, which only logs a warning.
#[test]
fn a_color_that_cannot_be_read_draws_no_box() {
    let dir = TempDir::new();
    let mut ui = opened(&dir, vec![text_at("a", 0, 0)], "nonsense");
    click_row(&mut ui, "a", Modifiers::NONE);
    assert!(boxes(&mut ui).is_empty());
}

#[test]
fn a_shape_alone_has_its_handles() {
    let dir = TempDir::new();
    let mut ui = opened(&dir, vec![shape_at("s", 100, 100)], "#FF00FF00");
    assert!(handles(&ui).is_empty());
    click_row(&mut ui, "s", Modifiers::NONE);
    assert!(handles(&ui).contains(&(150.0, 150.0)), "{:?}", handles(&ui));
}

#[test]
fn the_group_a_drag_would_enter_is_marked() {
    let dir = TempDir::new();
    let items = vec![
        text_at("a", 0, 0),
        group("G", vec![shape_at("in", 200, 200)]),
    ];
    let mut ui = opened(&dir, items, "#FF00FF00");
    let from = on_canvas(&ui, 10.0, 10.0);
    ui.drag_at(from);
    ui.run();
    assert!(outlines(&ui, TARGET).is_empty());
    ui.hover_at(on_canvas(&ui, 220.0, 220.0));
    ui.run();
    let around = [
        (200.0, 200.0),
        (250.0, 200.0),
        (250.0, 250.0),
        (200.0, 250.0),
    ];
    assert_eq!(outlines(&ui, TARGET), [around.to_vec()]);
    ui.drop_at(pos2(from.x, from.y));
    ui.run();
}
