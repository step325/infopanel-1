//! The points where the Linux port of the library differs from the Windows DLL.

/// Which behaviour to follow at each point. The default is that of Windows; the
/// analysis documents none of the Linux ones as tried on a panel.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SerialVariant {
    /// Raise DTR and RTS on revision A.
    pub rev_a_control_lines: bool,
    /// Want a greeting of exactly 23 bytes from revision C, of 24 from E, and
    /// from E only the 8.8" and 11.3" panels.
    pub exact_greeting: bool,
    /// Give revision E five seconds for each read and write instead of one.
    pub rev_e_five_seconds: bool,
    /// Join the blocks of revisions C and E in writes of at most 64 KiB.
    pub grouped_blocks: bool,
    /// Empty the buffers before closing a revision E port.
    pub rev_e_discards_on_close: bool,
    /// Tell the 2.1" panel its true size, so that whole pictures can be sent;
    /// Windows takes it for 480x1920 and always sends tiles.
    pub true_round_size: bool,
}

impl SerialVariant {
    /// The DLL the C# program uses.
    pub const WINDOWS: Self = Self {
        rev_a_control_lines: false,
        exact_greeting: false,
        rev_e_five_seconds: false,
        grouped_blocks: false,
        rev_e_discards_on_close: false,
        true_round_size: false,
    };

    /// The sources of the Linux port.
    pub const LINUX: Self = Self {
        rev_a_control_lines: true,
        exact_greeting: true,
        rev_e_five_seconds: true,
        grouped_blocks: true,
        rev_e_discards_on_close: true,
        true_round_size: true,
    };
}
