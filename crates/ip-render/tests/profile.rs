//! A whole profile with every kind of item against the PNG `tools/oracle/profile` draws
//! with the original `PanelDraw.Run`: shapes and their gradients, guides, groups, grid,
//! selection and hovered group.

#![allow(clippy::unwrap_used, clippy::print_stdout)]

mod chart_common;
mod common;
mod image_common;
mod profile_scene;

use std::fs;

use common::{Budget, data_in, mismatch};
use ip_model::DisplayItem;
use ip_render::{Pixels, compare};
use profile_scene::regions::{Region, SCENES};
use profile_scene::{all, items, render, scenes, sensors};

/// The pixels that differ outside every region.
fn strays(name: &str, actual: &Pixels, regions: &[Region]) -> Vec<(usize, usize)> {
    let reference = fs::read(data_in("profile", &format!("{name}.png"))).unwrap();
    let reference = Pixels::from_png(&reference).unwrap();
    let diff = compare(&reference, actual, 3).unwrap().diff;
    let width = diff.width() as usize;
    let inside = |x, y| {
        regions.iter().any(|&(left, top, across, down)| {
            (left..left + across).contains(&x) && (top..top + down).contains(&y)
        })
    };
    // `compare` marks in red what is over the tolerance, in blue, green, red, alpha.
    let pixels = diff.data().as_chunks::<4>().0.iter().enumerate();
    pixels
        .filter(|(_, pixel)| **pixel == [0, 0, 255, 255])
        .map(|(at, _)| (at % width, at / width))
        .filter(|&(x, y)| !inside(x, y))
        .collect()
}

fn kind(item: &DisplayItem) -> Option<usize> {
    Some(match item {
        DisplayItem::Text(_) => 0,
        DisplayItem::Sensor(_) => 1,
        DisplayItem::Clock(_) => 2,
        DisplayItem::Calendar(_) => 3,
        DisplayItem::TableSensor(_) => 4,
        DisplayItem::Image(_) => 5,
        DisplayItem::HttpImage(_) => 6,
        DisplayItem::SensorImage(_) => 7,
        DisplayItem::Gauge(_) => 8,
        DisplayItem::Graph(_) => 9,
        DisplayItem::Bar(_) => 10,
        DisplayItem::Donut(_) => 11,
        DisplayItem::Shape(_) => 12,
        DisplayItem::Guide(_) => 13,
        DisplayItem::Group(_) => 14,
        DisplayItem::Opaque(_) => return None,
    })
}

#[test]
fn the_profile_of_the_tests_holds_every_kind_of_item() {
    let items = items("everything");
    let mut found = [false; 15];
    for item in all(&items) {
        found[kind(item).unwrap()] = true;
    }
    assert_eq!(found, [true; 15]);
}

#[test]
fn every_scene_of_the_profile_looks_like_the_oracle_observed() {
    let data = sensors();
    let mut failed = Vec::new();
    let scenes = scenes();
    assert_eq!(scenes.len(), SCENES.len());
    for row in &scenes {
        let name = &row[0];
        let actual = render(row, &data);
        let found = SCENES.iter().find(|(scene, ..)| scene == name);
        let &(_, regions, pixels, max_delta) = found.unwrap();
        let strays = strays(name, &actual, regions);
        if !strays.is_empty() {
            let first = &strays[..strays.len().min(5)];
            failed.push(format!(
                "{name}: {} outside the regions, {first:?}",
                strays.len()
            ));
        }
        failed.extend(mismatch(
            "profile",
            name,
            &actual,
            Budget { pixels, max_delta },
        ));
    }
    assert!(failed.is_empty(), "scenes that differ: {failed:?}");
}
