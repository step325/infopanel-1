//! The serial Turing panels: revision A (3.5"), C (5") and E (8.8" Rev 1.0 and
//! 2.1"). Pictures go out whole or as the rectangles that changed.
//!
//! Port of `Services/TuringPanelSerialTask.cs` and of the Windows
//! `TuringSmartScreenLib.dll` it drives. Where the Linux port of the library
//! differs, [`SerialVariant`] selects it. Revision B (XuanFang) is not ported.

mod blocks;
mod discovery;
mod driver;
mod message;
mod model;
mod rev_a;
mod rev_ce;
mod screen;
mod session;
mod talk;
mod tiles;
mod variant;

pub use discovery::{SerialLinks, discover};
pub use driver::TuringSerialDriver;
pub use model::{Revision, TuringSerialModel};
pub use variant::SerialVariant;

use std::time::Duration;

/// The longest a serial panel thread takes to end once its stop is raised, with
/// the default exit budget and ports that keep their deadlines: what to give
/// [`crate::PanelSet::stop_all`]. It adds the write during which the stop may be
/// raised, the ceiling of the message under way, then the exit budget and the
/// last write it lets start. Not counted: the time the feed takes to draw.
pub const STOP_LIMIT: Duration = crate::message::STOP_CEILING
    .saturating_add(crate::context::EXIT_BUDGET)
    .saturating_add(driver::SLOW_TIMEOUT.as_duration())
    .saturating_add(driver::SLOW_TIMEOUT.as_duration());
