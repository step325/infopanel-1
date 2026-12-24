//! A profile: the canvas, its window on the desktop and the defaults of its items.

mod document;
mod schema;
mod window;

use ip_dotnet::xml::Guid;

use crate::item::normalize::mark;
use crate::item::properties::Layout;

pub use document::{Profiles, read_profile, read_profiles, write_profile, write_profiles};
pub use window::TargetWindow;

/// `Profile`, in the order .NET writes its properties.
#[derive(Debug, Clone, PartialEq)]
pub struct Profile {
    /// Names the files of the profile. Nil in the default: whoever creates a profile
    /// gives it its own.
    pub guid: Guid,
    /// Name shown to the user.
    pub name: String,
    /// Width of the canvas, in pixels.
    pub width: i32,
    /// Height of the canvas.
    pub height: i32,
    /// The window can be dragged.
    pub drag: bool,
    /// Color behind the items.
    pub background_color: String,
    /// Shown on the desktop.
    pub active: bool,
    /// Above the other windows.
    pub topmost: bool,
    /// Font of new items. Empty in the default: the program takes the first of the PC.
    pub font: String,
    /// Size of that font.
    pub font_size: i32,
    /// Color of new items.
    pub color: String,
    /// Horizontal position of the window, from the corner of its monitor.
    pub window_x: i32,
    /// Vertical position.
    pub window_y: i32,
    /// The monitor the window goes to.
    pub target_window: Option<TargetWindow>,
    /// The window can be resized.
    pub resize: bool,
    /// Hides the window unless both name and size of the monitor match.
    pub strict_window_matching: bool,
    /// Process names, separated by commas, that make the profile appear.
    pub trigger_process_names: Option<String>,
    /// Selected in the list; the program saves it though it means to ignore it.
    pub is_selected: bool,
    /// Draws the frame rate.
    pub show_fps: bool,
    /// Draws with OpenGL.
    pub open_gl: bool,
    /// Scale of the text of the items.
    pub font_scale: f32,
    /// The elements of the file it came from.
    pub layout: Layout,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            guid: Guid::default(),
            name: "Profile".to_owned(),
            width: 600,
            height: 400,
            drag: true,
            background_color: "#FFFFFFFF".to_owned(),
            active: true,
            topmost: false,
            font: String::new(),
            font_size: 26,
            color: "#FF000000".to_owned(),
            window_x: 0,
            window_y: 0,
            target_window: None,
            resize: true,
            strict_window_matching: false,
            trigger_process_names: None,
            is_selected: false,
            show_fps: false,
            open_gl: false,
            font_scale: 1.33,
            layout: Layout::default(),
        }
    }
}

impl Profile {
    /// What the setters of the program change while reading: colors get their `#`.
    pub fn normalize(&mut self) {
        mark([&mut self.background_color, &mut self.color]);
    }
}
