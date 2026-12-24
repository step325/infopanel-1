//! The properties of a shape (`ShapeProperties.xaml`): frame, fill, and a gradient that
//! can turn.

use eframe::egui::Ui;
use ip_model::{DisplayItem, GradientType, ShapeItem, ShapeType};

use super::chart::{self, At, Half};
use crate::number::Rule;
use crate::text::{charts as text, properties};
use crate::widgets::{color_field, named, slider, text_box};

const SHAPES: [ShapeType; 12] = [
    ShapeType::Rectangle,
    ShapeType::Capsule,
    ShapeType::Trapezoid,
    ShapeType::Parallelogram,
    ShapeType::Ellipse,
    ShapeType::Triangle,
    ShapeType::Pentagon,
    ShapeType::Hexagon,
    ShapeType::Octagon,
    ShapeType::Star,
    ShapeType::Plus,
    ShapeType::Arrow,
];

const GRADIENTS: [GradientType; 6] = [
    GradientType::Linear,
    GradientType::Sweep,
    GradientType::Radial,
    GradientType::Diamond,
    GradientType::Reflected,
    GradientType::Spiral,
];

fn sizes(ui: &mut Ui, at: At, item: &ShapeItem) {
    // `Minimum="1"`.
    let rule = Rule::whole(1, i32::MAX);
    chart::number(ui, at, text::WIDTH, rule, item.width.into(), |item, v| {
        if let DisplayItem::Shape(shape) = item {
            shape.width = v as i32;
        }
    });
    chart::number(ui, at, text::HEIGHT, rule, item.height.into(), |item, v| {
        if let DisplayItem::Shape(shape) = item {
            shape.height = v as i32;
        }
    });
    if item.shape_type != ShapeType::Capsule {
        return;
    }
    let rule = Rule::whole(i32::MIN, i32::MAX);
    let radius = item.corner_radius.into();
    chart::number(ui, at, text::RADIUS, rule, radius, |item, v| {
        if let DisplayItem::Shape(shape) = item {
            shape.corner_radius = v as i32;
        }
    });
}

fn frame_and_fill(ui: &mut Ui, at: At, item: &mut ShapeItem) {
    chart::switched(
        ui,
        text::SHOW_FRAME,
        &mut item.show_frame,
        text::FRAME_COLOR,
        &mut item.frame_color,
    );
    let rule = Rule::whole(1, i32::MAX);
    let thickness = item.frame_thickness.into();
    chart::number(ui, at, text::FRAME_THICKNESS, rule, thickness, |item, v| {
        if let DisplayItem::Shape(shape) = item {
            shape.frame_thickness = v as i32;
        }
    });
    chart::switched(
        ui,
        text::FILL_SHAPE,
        &mut item.show_fill,
        text::FILL_COLOR,
        &mut item.fill_color,
    );
}

fn gradient(ui: &mut Ui, item: &mut ShapeItem) {
    ui.checkbox(&mut item.show_gradient, text::ADD_GRADIENT);
    let kind = &mut item.gradient_type;
    named(
        ui,
        text::GRADIENT_TYPE,
        kind,
        &GRADIENTS,
        GradientType::as_xml,
    );
    slider(
        ui,
        text::GRADIENT_ANGLE,
        &mut item.gradient_angle,
        -180..=180,
    );
    let speed = &mut item.gradient_animation_speed;
    slider(ui, text::ANIMATION_SPEED, speed, 0..=3600);
    color_field(ui, text::GRADIENT_COLOR_1, &mut item.gradient_color);
    color_field(ui, text::GRADIENT_COLOR_2, &mut item.gradient_color2);
}

pub(super) fn show(ui: &mut Ui, at: At, item: &mut ShapeItem) {
    chart::halves(ui, |ui, half| match half {
        Half::First => {
            text_box(ui, text::NAME, &mut item.base.name, usize::MAX);
            sizes(ui, at, item);
            frame_and_fill(ui, at, item);
        }
        Half::Second => {
            named(
                ui,
                text::TYPE,
                &mut item.shape_type,
                &SHAPES,
                ShapeType::as_xml,
            );
            slider(
                ui,
                properties::ROTATION,
                &mut item.base.rotation,
                -180..=180,
            );
            gradient(ui, item);
        }
    });
}
