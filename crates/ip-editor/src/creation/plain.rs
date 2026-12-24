//! The items without a sensor.

use ip_model::{
    CalendarItem, ClockItem, DisplayItem, GroupItem, GuideItem, ImageItem, ItemBase, Profile,
    ShapeItem, TextItem, TextStyle,
};

use super::NewItem;

pub(super) fn named(name: &str) -> ItemBase {
    ItemBase {
        name: name.to_owned(),
        ..ItemBase::default()
    }
}

/// Font, size and color of the profile. A size the C# setter refuses is left out.
pub(super) fn style(profile: &Profile) -> TextStyle {
    let default = TextStyle::default();
    let font_size = Some(profile.font_size).filter(|size| *size > 0);
    TextStyle {
        font: profile.font.clone(),
        font_size: font_size.unwrap_or(default.font_size),
        color: profile.color.clone(),
        ..default
    }
}

fn text(name: &str, profile: &Profile) -> DisplayItem {
    DisplayItem::Text(TextItem {
        base: named(name),
        style: style(profile),
        ..TextItem::default()
    })
}

fn guide(profile: &Profile) -> DisplayItem {
    let mut base = named("Guide");
    (base.x, base.y) = (profile.width / 2, profile.height / 2);
    DisplayItem::Guide(GuideItem {
        base,
        length: profile.width.min(profile.height),
        ..GuideItem::default()
    })
}

pub(super) fn build(new: &NewItem, profile: &Profile) -> DisplayItem {
    let upper = TextStyle {
        uppercase: true,
        ..style(profile)
    };
    match new {
        NewItem::HardwareName(name) => text(name, profile),
        NewItem::Image => DisplayItem::Image(ImageItem {
            base: named("Image"),
            ..ImageItem::default()
        }),
        NewItem::Clock => DisplayItem::Clock(ClockItem {
            base: named("Clock"),
            style: upper,
            ..ClockItem::default()
        }),
        NewItem::Calendar => DisplayItem::Calendar(CalendarItem {
            base: named("Calendar"),
            style: upper,
            ..CalendarItem::default()
        }),
        NewItem::Shape => DisplayItem::Shape(ShapeItem {
            base: named("Shape"),
            ..ShapeItem::default()
        }),
        NewItem::Group => DisplayItem::Group(GroupItem {
            base: named("New Group"),
            ..GroupItem::default()
        }),
        NewItem::Guide => guide(profile),
        // A sensor is built by the other module.
        NewItem::Text | NewItem::Sensor(..) => text("Custom Text", profile),
    }
}
