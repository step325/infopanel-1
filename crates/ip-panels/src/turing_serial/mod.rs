//! The serial Turing panels: revision A (3.5"), C (5") and E (8.8" Rev 1.0 and
//! 2.1"). Pictures go out whole or as the rectangles that changed.
//!
//! Port of `Services/TuringPanelSerialTask.cs` and of the Windows
//! `TuringSmartScreenLib.dll` it drives. Where the Linux port of the library
//! differs, [`SerialVariant`] selects it. Revision B (XuanFang) is not ported.

mod blocks;
mod debts;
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

pub use debts::SerialDebts;
pub use discovery::{SerialLinks, discover};
pub use driver::TuringSerialDriver;
pub use model::{Revision, TuringSerialModel};
pub use variant::SerialVariant;
