//! The scenes of `tools/oracle/profile`: a profile with every kind of item, its sensors,
//! its pictures and the marks of the editor.

#![allow(dead_code, clippy::unwrap_used)]

pub mod regions;

use std::fs;
use std::sync::Arc;
use std::time::Duration;

use ip_eval::Locale;
use ip_model::{DisplayItem, ItemId, Profile, read_display_items};
use ip_render::{
    Decorations, FpsReading, FrameContext, Grid, Pixels, Rendered, Renderer, Selection,
};
use ip_sensors::{Cell, History, Snapshot, Table, Value};

use crate::chart_common::{history, number as reading, snapshot};
use crate::common::{context, data_in, full, number, rows_in};
use crate::image_common::{Web, assets};

/// The rows of `tables.tsv` as the sensors publish them.
fn tables() -> Vec<(String, Value)> {
    let rows = rows_in("profile", "tables.tsv");
    let grouped = rows.chunk_by(|a, b| a[0] == b[0]);
    let table = |lines: &[Vec<String>]| {
        let cells = |line: &Vec<String>| line[1].split('|').map(str::to_owned).collect::<Vec<_>>();
        let columns = cells(&lines[0]).into_iter().map(Into::into).collect();
        let text = |text: String| Cell::Text(text.into());
        let body = lines[1..]
            .iter()
            .map(|line| cells(line).into_iter().map(text).collect());
        let table = Table {
            columns,
            rows: body.collect(),
            default_format: "".into(),
        };
        (lines[0][0].clone(), Value::Table(Arc::new(table)))
    };
    grouped.map(table).collect()
}

pub fn sensors() -> (Arc<Snapshot>, History) {
    let rows = rows_in("profile", "sensors.tsv");
    let series: Vec<(&str, Vec<f64>)> = rows
        .iter()
        .map(|row| (row[0].as_str(), row[2].split(',').map(number).collect()))
        .collect();
    let series: Vec<(&str, &[f64])> = series.iter().map(|(n, s)| (*n, s.as_slice())).collect();
    let current = rows
        .iter()
        .map(|row| (row[0].clone(), reading(number(&row[1]))));
    let addresses = rows_in("profile", "web.tsv")
        .into_iter()
        .map(|row| (row[0].clone(), Value::Text(row[1].as_str().into())));
    let values = current.chain(tables()).chain(addresses);
    (snapshot(values), history(&series))
}

pub fn items(name: &str) -> Vec<DisplayItem> {
    let bytes = fs::read(data_in("profile", &format!("{name}.xml"))).unwrap();
    let mut items = read_display_items(&bytes).unwrap();
    items.normalize();
    items.items
}

/// Every item, those of the groups included.
pub fn all(items: &[DisplayItem]) -> Vec<&DisplayItem> {
    let mut found = Vec::new();
    for item in items {
        found.push(item);
        if let DisplayItem::Group(group) = item {
            found.extend(all(&group.items));
        }
    }
    found
}

pub fn ids(items: &[DisplayItem], names: &str) -> Vec<ItemId> {
    let names: Vec<&str> = names.split(',').collect();
    all(items)
        .into_iter()
        .filter_map(DisplayItem::base)
        .filter(|base| names.contains(&base.name.as_str()))
        .map(|base| base.id)
        .collect()
}

/// A renderer with the pictures of the scenes.
pub fn renderer() -> Renderer {
    let web = Arc::new(Web::default());
    for row in rows_in("profile", "web.tsv") {
        let file = assets()
            .join("00000000-0000-0000-0000-000000000000")
            .join(&row[2]);
        web.serve(&row[1], fs::read(file).unwrap());
    }
    let mut renderer = Renderer::new();
    renderer.set_assets_folder(assets());
    renderer.set_network(web);
    renderer
}

pub fn profile(row: &[String]) -> Profile {
    Profile {
        width: full(&row[2], &row[10]),
        height: full(&row[3], &row[10]),
        background_color: row[4].clone(),
        font_scale: number(&row[5]),
        name: "Profile".to_owned(),
        show_fps: row.len() > 11,
        ..Profile::default()
    }
}

/// What the scene of one row of `scenes.tsv` is drawn from.
pub struct Staged<'a, 'c> {
    pub renderer: Renderer,
    pub profile: Profile,
    pub items: Vec<DisplayItem>,
    pub context: FrameContext<'c>,
    pub decorations: Decorations<'a>,
}

impl Staged<'_, '_> {
    pub fn draw(&mut self, millis: u64) -> Rendered {
        self.context.charts.now = Duration::from_millis(millis);
        self.context.utc_millis = millis as i64;
        let (items, decorations) = (&self.items, &self.decorations);
        let rendered =
            self.renderer
                .render_decorated(&self.profile, items, &self.context, decorations);
        rendered.unwrap()
    }
}

/// Draws the scene once, to start the animations and to ask for the pictures, and again
/// at the time of the row; then hands it to `then` with that last frame.
pub fn staged<T>(
    row: &[String],
    data: &(Arc<Snapshot>, History),
    then: impl FnOnce(&mut Staged<'_, '_>, Rendered) -> T,
) -> T {
    let items = items(&row[1]);
    let selected = ids(&items, &row[7]);
    let hover = ids(&items, &row[8]).first().copied();
    let grid = (row[9] != "-").then(|| Grid {
        spacing: number(&row[9]),
        color: "#1A808080",
    });
    let decorations = Decorations {
        guides: true,
        selection: Some(Selection {
            items: &selected,
            color: "#FF00FF00",
            grid,
        }),
        hover_group: hover,
        fps: row.get(11).map(|figures| {
            let (frames, millis) = figures.split_once(',').unwrap();
            FpsReading {
                frames_per_second: number(frames),
                frame_time_ms: number(millis),
            }
        }),
    };
    let locale = Locale::INVARIANT;
    let mut frame_context = context(&data.0, &locale);
    frame_context.charts.history = &data.1;
    frame_context.scale = number(&row[10]);
    let mut scene = Staged {
        renderer: renderer(),
        profile: profile(row),
        items,
        context: frame_context,
        decorations,
    };
    scene.draw(0);
    assert!(scene.renderer.wait_for_images(Duration::from_secs(20)));
    let rendered = scene.draw(number(&row[6]));
    assert!(rendered.failures.is_empty(), "{:?}", rendered.failures);
    then(&mut scene, rendered)
}

/// The pixels of the scene of one row.
pub fn render(row: &[String], data: &(Arc<Snapshot>, History)) -> Pixels {
    staged(row, data, |_, rendered| {
        Pixels::from_frame(&rendered.frame).unwrap()
    })
}

pub fn scenes() -> Vec<Vec<String>> {
    rows_in("profile", "scenes.tsv")
}
