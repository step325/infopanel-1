//! `GetGradientAnimationOffset`: the angle of a gradient that turns by itself.

use std::collections::HashMap;
use std::time::Duration;

use ip_model::{DisplayItem, ItemId, ShapeItem};

/// Since when each shape turns. The C# starts the clock of an item when it makes it; here
/// it starts at the first frame of the profile that holds the item, shown or not, so
/// that the shapes of a profile stay in phase.
#[derive(Default)]
pub(crate) struct ShapeClocks {
    started: HashMap<ItemId, Duration>,
}

/// With a speed the angle set by the user gives only the direction.
fn animated(set: i32, speed: i32, seconds: f64) -> i32 {
    if speed == 0 {
        return set;
    }
    let turned = seconds * f64::from(speed);
    let turned = if set < 0 { -turned } else { turned };
    // `(int)`, which .NET saturates too.
    let angle = turned as i32 % 360;
    if angle < 0 { angle + 360 } else { angle }
}

impl ShapeClocks {
    /// Starts the clock of every shape not met yet, in groups too.
    pub(crate) fn start(&mut self, items: &[DisplayItem], now: Duration) {
        for item in items {
            match item {
                DisplayItem::Shape(shape) => {
                    self.started.entry(shape.base.id).or_insert(now);
                }
                DisplayItem::Group(group) => self.start(&group.items, now),
                _ => {}
            }
        }
    }

    pub(crate) fn angle(&mut self, item: &ShapeItem, now: Duration) -> i32 {
        let started = *self.started.entry(item.base.id).or_insert(now);
        let seconds = now.saturating_sub(started).as_secs_f64();
        animated(item.gradient_angle, item.gradient_animation_speed, seconds)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use ip_model::ShapeItem;

    use super::{ShapeClocks, animated};

    /// Deduced from the C#; the oracle of the profile checks two of these on the pixels.
    #[test]
    fn the_angle_follows_the_time_and_only_the_sign_of_the_setting_deduced() {
        assert_eq!(animated(75, 0, 100.0), 75);
        assert_eq!(animated(-75, 0, 100.0), -75);
        assert_eq!(animated(75, 300, 1.234), 10);
        assert_eq!(animated(0, 300, 1.234), 10);
        assert_eq!(animated(-1, 300, 1.234), 350);
        assert_eq!(animated(0, -300, 1.234), 350);
        assert_eq!(animated(-1, 360, 1.0), 0);
    }

    #[test]
    fn each_shape_keeps_the_start_of_its_own_clock_deduced() {
        let mut clocks = ShapeClocks::default();
        let item = ShapeItem {
            gradient_animation_speed: 10,
            ..ShapeItem::default()
        };
        let other = ShapeItem {
            gradient_animation_speed: 10,
            ..ShapeItem::default()
        };
        let second = Duration::from_secs;
        assert_eq!(clocks.angle(&item, second(5)), 0);
        assert_eq!(clocks.angle(&item, second(8)), 30);
        assert_eq!(clocks.angle(&other, second(8)), 0);
        assert_eq!(clocks.angle(&item, second(9)), 40);
    }
}
