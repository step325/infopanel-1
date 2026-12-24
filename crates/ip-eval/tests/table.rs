//! Columns and cells of a plugin table, against `PanelDraw.DrawTableSensorDisplay`
//! (`tools/oracle/eval`, observed). The oracle draws with lines 10 pixels high.

mod common;

use common::{binding, locale, publish, rows, table};
use ip_eval::{TableContent, table_content};
use ip_model::TableSensorItem;

const TABLE: &str = include_str!("data/table.tsv");

/// The calls the C# makes to draw this content: `x,y,right,width,text`.
fn calls(content: &TableContent) -> String {
    let mut calls = Vec::new();
    for column in &content.columns {
        let at = |y: i32, text: &str| {
            let right = u8::from(column.right_align);
            format!("{},{y},{right},{},{text}", column.x, column.width)
        };
        if content.header {
            calls.push(at(0, &column.title));
        }
        for (line, cell) in (i32::from(content.header)..).zip(&column.cells) {
            if let Some(text) = cell {
                calls.push(at(line * 10, text));
            }
        }
    }
    calls.join(";")
}

#[test]
fn the_table_is_drawn_like_the_original() {
    for row in rows(TABLE) {
        let lines: Vec<&str> = row
            .text("rows")
            .split(';')
            .filter(|l| !l.is_empty())
            .collect();
        let snapshot = publish("plugin", "", Some(table(3, &lines)));
        let item = TableSensorItem {
            plugin_sensor_id: binding("plugin").plugin_sensor_id,
            table_format: row.text("format").to_owned(),
            max_rows: row.int("max_rows"),
            show_header: row.flag("header"),
            style: {
                let mut style = TableSensorItem::default().style;
                style.right_align = row.flag("right");
                style
            },
            ..TableSensorItem::default()
        };
        let content = table_content(&item, &snapshot, &locale(row.text("culture"))).unwrap();
        assert_eq!(calls(&content), row.text("out"), "{}", row.text("format"));
    }
}

/// Deduced: the C# throws on a negative column and loses the frame; the entry is skipped.
#[test]
fn a_negative_column_is_skipped() {
    let snapshot = publish("plugin", "", Some(table(1, &["t:a"])));
    let item = TableSensorItem {
        plugin_sensor_id: "s".to_owned(),
        table_format: "-1:50|0:20".to_owned(),
        ..TableSensorItem::default()
    };
    let content = table_content(&item, &snapshot, &locale("invariant")).unwrap();
    assert_eq!(calls(&content), "0,0,0,20,Col 0;0,10,0,20,a");
}

#[test]
fn without_a_table_there_is_no_content() {
    let item = TableSensorItem {
        plugin_sensor_id: "s".to_owned(),
        ..TableSensorItem::default()
    };
    let snapshot = publish("plugin", "", None);
    assert!(table_content(&item, &snapshot, &locale("invariant")).is_none());
}
