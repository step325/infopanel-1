//! The one place between the two threads of a panel.

use std::sync::Arc;

use ip_frame::{AlphaType, Frame, PixelFormat, Rotation};
use ip_model::{DisplayMask, Guid};
use ip_panels::{FramePlan, PanelFeed, PanelSettings};

use super::{Desk, Feed};
use crate::panels::wanted::Live;

const PROFILE: Guid = Guid::from_bytes([1; 16]);

fn live(profile: Option<Guid>) -> Live {
    Live {
        profile,
        settings: PanelSettings::default(),
        mask: DisplayMask::None,
        flicker_fix: false,
        screen_on: true,
    }
}

fn plan(width: u32) -> FramePlan {
    FramePlan {
        width,
        height: 2,
        format: PixelFormat::Rgba8888,
        alpha: AlphaType::Opaque,
        rotation: Rotation::None,
    }
}

fn picture() -> Arc<Frame> {
    Arc::new(Frame::black(2, 2, PixelFormat::Rgba8888).unwrap())
}

/// 06-67: the panel takes the last picture made, the same until there is another and
/// none that does not fit it. While the first one of another profile is drawn it keeps
/// the last, as the C# sends nothing new while it draws; with no profile it has none.
#[test]
fn the_panel_is_given_the_last_picture_that_fits_it() {
    let desk = Arc::new(Desk::new(live(Some(PROFILE))));
    let mut feed = Feed(desk.clone());
    let made = picture();
    desk.put(PROFILE, Ok(made.clone()));
    let taken = feed.frame(&plan(2)).unwrap().unwrap();
    assert!(Arc::ptr_eq(&taken, &made));
    assert!(Arc::ptr_eq(&feed.frame(&plan(2)).unwrap().unwrap(), &made));
    assert_eq!(desk.order().plan, Some(plan(2)), "the drawing side is told");
    assert!(feed.frame(&plan(4)).unwrap().is_none(), "another size");
    let other = Guid::from_bytes([2; 16]);
    desk.set_live(live(Some(other)));
    // Past the wait for the first picture, and nothing has been drawn.
    let kept = feed.frame(&plan(2)).unwrap().unwrap();
    assert!(Arc::ptr_eq(&kept, &made), "black while drawing");
    let next = picture();
    desk.put(other, Ok(next.clone()));
    assert!(Arc::ptr_eq(&feed.frame(&plan(2)).unwrap().unwrap(), &next));
    desk.set_live(live(None));
    assert!(feed.frame(&plan(2)).unwrap().is_none(), "no profile");
    desk.set_live(live(Some(PROFILE)));
    assert!(feed.frame(&plan(2)).unwrap().is_none(), "back from none");
}

/// A picture that could not be made restarts the panel, once.
#[test]
fn a_picture_that_cannot_be_made_is_told_once() {
    let desk = Arc::new(Desk::new(live(Some(PROFILE))));
    let mut feed = Feed(desk.clone());
    desk.put(PROFILE, Err("no memory".to_owned()));
    assert_eq!(feed.frame(&plan(2)).unwrap_err(), "no memory");
    assert!(feed.frame(&plan(2)).unwrap().is_none());
}
