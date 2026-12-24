//! The items that show a sensor.

use ip_model::{
    BarItem, DisplayItem, DonutItem, GaugeItem, GraphItem, HttpImageItem, ImageProperties,
    ItemBase, Profile, SensorBinding, SensorImageItem, SensorItem, TableSensorItem, TextStyle,
};

use super::SensorShape;
use super::plain::{named, style};
use crate::EditorError;
use crate::sensor::{SensorKey, SensorPick};

/// Side of a new image bound to a sensor.
const IMAGE_SIDE: i32 = 100;

fn value(base: ItemBase, binding: SensorBinding, unit: &str, profile: &Profile) -> DisplayItem {
    DisplayItem::Sensor(SensorItem {
        base,
        style: style(profile),
        binding,
        unit: unit.to_owned(),
        ..SensorItem::default()
    })
}

/// A new donut has no frame, a grey background, sides of 100 and is turned by 90.
fn donut(base: ItemBase, binding: SensorBinding) -> DisplayItem {
    let mut donut = DonutItem {
        base,
        binding,
        ..DonutItem::default()
    };
    donut.base.rotation = 90;
    donut.chart.frame = false;
    "#FFDCDCDC".clone_into(&mut donut.chart.background_color);
    (donut.chart.width, donut.chart.height) = (IMAGE_SIDE, IMAGE_SIDE);
    DisplayItem::Donut(donut)
}

fn picture(image: ImageProperties) -> ImageProperties {
    ImageProperties {
        width: IMAGE_SIDE,
        height: IMAGE_SIDE,
        ..image
    }
}

/// The table takes neither size nor color from the profile. The original gives it the
/// first font of the PC, which the editor does not know: it takes the profile's.
fn table(base: ItemBase, pick: &SensorPick, profile: &Profile) -> Result<DisplayItem, EditorError> {
    let SensorKey::Plugin(id) = &pick.key else {
        return Err(EditorError::NotFromPlugin);
    };
    let default = TableSensorItem::default();
    let format = pick.table_format.clone();
    Ok(DisplayItem::TableSensor(TableSensorItem {
        base,
        style: TextStyle {
            font: profile.font.clone(),
            ..TextStyle::default()
        },
        sensor_name: pick.name.clone(),
        plugin_sensor_id: id.clone(),
        table_format: format.unwrap_or_else(|| default.table_format.clone()),
        ..default
    }))
}

fn web_image(
    base: ItemBase,
    binding: SensorBinding,
    key: &SensorKey,
) -> Result<DisplayItem, EditorError> {
    if !matches!(key, SensorKey::Plugin(_)) {
        return Err(EditorError::NotFromPlugin);
    }
    let default = HttpImageItem::default();
    Ok(DisplayItem::HttpImage(HttpImageItem {
        base,
        binding,
        image: picture(default.image.clone()),
        ..default
    }))
}

pub(super) fn build(
    shape: SensorShape,
    pick: &SensorPick,
    profile: &Profile,
) -> Result<DisplayItem, EditorError> {
    let base = named(&pick.name);
    let mut binding = SensorBinding::default();
    pick.bind(&mut binding);
    Ok(match shape {
        SensorShape::Value => value(base, binding, &pick.unit, profile),
        SensorShape::Graph => DisplayItem::Graph(GraphItem {
            base,
            binding,
            ..GraphItem::default()
        }),
        SensorShape::Bar => DisplayItem::Bar(BarItem {
            base,
            binding,
            ..BarItem::default()
        }),
        SensorShape::Donut => donut(base, binding),
        SensorShape::Gauge => DisplayItem::Gauge(GaugeItem {
            base,
            binding,
            ..GaugeItem::default()
        }),
        SensorShape::Image => DisplayItem::SensorImage(SensorImageItem {
            base,
            binding,
            image: picture(ImageProperties::default()),
            ..SensorImageItem::default()
        }),
        SensorShape::HttpImage => web_image(base, binding, &pick.key)?,
        SensorShape::Table => table(base, pick, profile)?,
    })
}
