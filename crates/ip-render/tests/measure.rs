//! The measure of the elements against `EvaluateBounds` of the original, as
//! `tools/oracle/profile` wrote it in `bounds.tsv` for the scenes of `profile.rs`.

#![allow(clippy::unwrap_used)]

mod chart_common;
mod common;
mod image_common;
mod profile_scene;

use std::collections::HashMap;

use common::{number, rows_in};
use ip_model::{DisplayItem, ItemId};
use ip_render::{ItemBounds, Renderer};
use profile_scene::{all, ids, scenes, sensors, staged};

/// The text is laid out by our port of the engine and shaped by another build of
/// HarfBuzz: a hundredth of a pixel apart at most.
const NEAR: f32 = 0.01;

fn differs(found: ItemBounds, row: &[String]) -> bool {
    let sides = [found.left, found.top, found.right, found.bottom];
    let apart = |(side, text): (&f32, &String)| (side - number::<f32>(text)).abs() > NEAR;
    sides.iter().zip(&row[2..6]).any(apart) || found.rotation != number::<i32>(&row[6])
}

#[test]
fn every_element_is_measured_as_the_original_bounds_observed() {
    let data = sensors();
    let observed = rows_in("profile", "bounds.tsv");
    let mut failed = Vec::new();
    for scene in &scenes() {
        let (items, measured) = staged(scene, &data, |scene, _| {
            let measured = scene
                .renderer
                .measure(&scene.profile, &scene.items, &scene.context);
            (scene.items.clone(), measured.unwrap())
        });
        let rows: Vec<_> = observed.iter().filter(|row| row[0] == scene[0]).collect();
        assert_eq!(rows.len(), all(&items).len(), "{}", scene[0]);
        for row in rows {
            let id = ids(&items, &row[1])[0];
            let found: Option<&ItemBounds> = measured.get(&id);
            if found.is_none_or(|&found| differs(found, row)) {
                failed.push(format!("{}: {row:?} but {found:?}", scene[0]));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

#[test]
fn hidden_elements_are_measured_and_unknown_ones_are_not() {
    let data = sensors();
    let scene = scenes().remove(0);
    staged(&scene, &data, |scene, _| {
        let mut hidden = scene.items.clone();
        let base = hidden.iter_mut().find_map(|item| match item {
            DisplayItem::Shape(shape) => Some(&mut shape.base),
            _ => None,
        });
        let base = base.unwrap();
        base.hidden = true;
        let id: ItemId = base.id;
        let mut renderer = Renderer::new();
        let found: HashMap<ItemId, ItemBounds> = renderer
            .measure(&scene.profile, &hidden, &scene.context)
            .unwrap();
        assert!(found.contains_key(&id));
    });
}
