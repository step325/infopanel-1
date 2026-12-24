//! What is registered for the hotkeys of the settings, as `GlobalHotkeyService.cs`
//! (`:135-205`): those of the panels, then those of the bundled stopwatch.

mod codes;
mod switch;

use ip_model::{Guid, HotkeyBinding, Key, Listed, Modifiers, StopwatchHotkeys};

pub use codes::{modifier_bits, virtual_key};
pub use switch::{SwitchError, switch_profile};

/// The identifier of the bundled stopwatch plugin (`StopwatchHotkeySupport.cs:6`).
pub const STOPWATCH_PLUGIN_ID: &str = "infopanel-stopwatch";

/// A held combination acts once (`MOD_NOREPEAT`).
const MOD_NOREPEAT: u32 = 0x4000;

/// What the bundled stopwatch is asked to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopwatchAction {
    /// Starts it.
    Start,
    /// Stops it.
    Stop,
    /// Sets it back to zero.
    Reset,
}

impl StopwatchAction {
    /// The name of the action of the plugin.
    pub fn method(self) -> &'static str {
        match self {
            Self::Start => "Start",
            Self::Stop => "Stop",
            Self::Reset => "Reset",
        }
    }
}

/// What a hotkey does when pressed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HotkeyAction {
    /// Show a profile on a panel: see [`switch_profile`].
    ShowProfile {
        /// Family of the panel, as the file says it.
        device_type: String,
        /// Identifier of the panel.
        device_id: String,
        /// The profile to show.
        profile: Guid,
    },
    /// Invoke an action of the plugin [`STOPWATCH_PLUGIN_ID`].
    Stopwatch(StopwatchAction),
}

/// A hotkey to register.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hotkey {
    /// The `MOD_` flags of Windows, no repetition included.
    pub modifiers: u32,
    /// The virtual key code.
    pub virtual_key: u32,
    /// What it does.
    pub action: HotkeyAction,
}

/// Why a hotkey of the settings is not registered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkipReason {
    /// Ctrl, Alt, Shift or Win is required.
    NoModifier,
    /// The name of the key or of a modifier is not one of WPF.
    UnknownText,
    /// Windows has no code for the key.
    NoVirtualCode,
}

/// A hotkey of the settings that is not registered, with its texts for the log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skipped {
    /// Names of `ModifierKeys`.
    pub modifiers: String,
    /// Name of a `Key`.
    pub name: String,
    /// Why.
    pub reason: SkipReason,
}

/// The hotkeys of the settings: those to register and those that cannot be.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HotkeyPlan {
    /// In the order of registration.
    pub hotkeys: Vec<Hotkey>,
    /// Set but not registrable. One that is not set at all is not here.
    pub skipped: Vec<Skipped>,
}

impl HotkeyPlan {
    fn add(&mut self, modifiers: &str, name: &str, action: HotkeyAction) {
        match chord(modifiers, name) {
            Ok(None) => {}
            Ok(Some((bits, code))) => self.hotkeys.push(Hotkey {
                modifiers: bits | MOD_NOREPEAT,
                virtual_key: code,
                action,
            }),
            Err(reason) => self.skipped.push(Skipped {
                modifiers: modifiers.to_owned(),
                name: name.to_owned(),
                reason,
            }),
        }
    }
}

/// The flags and the code of a combination; `None` when no key is set.
fn chord(modifiers: &str, name: &str) -> Result<Option<(u32, u32)>, SkipReason> {
    let key = Key::from_xml(name).ok_or(SkipReason::UnknownText)?;
    if key == Key::default() {
        return Ok(None);
    }
    let modifiers = Modifiers::from_xml(modifiers).ok_or(SkipReason::UnknownText)?;
    let bits = modifier_bits(modifiers);
    if bits == 0 {
        return Err(SkipReason::NoModifier);
    }
    match virtual_key(key) {
        0 => Err(SkipReason::NoVirtualCode),
        code => Ok(Some((bits, u32::from(code)))),
    }
}

/// The hotkeys to register for the settings.
pub fn hotkey_plan(bindings: &[Listed<HotkeyBinding>], stopwatch: &StopwatchHotkeys) -> HotkeyPlan {
    let mut plan = HotkeyPlan::default();
    for binding in bindings.iter().filter_map(Listed::known) {
        let action = HotkeyAction::ShowProfile {
            device_type: binding.device_type.clone(),
            device_id: binding.device_id.clone(),
            profile: binding.profile_guid,
        };
        plan.add(&binding.modifier_keys, &binding.key, action);
    }
    let watch = [
        (&stopwatch.start, StopwatchAction::Start),
        (&stopwatch.stop, StopwatchAction::Stop),
        (&stopwatch.reset, StopwatchAction::Reset),
    ];
    for (shortcut, action) in watch {
        let action = HotkeyAction::Stopwatch(action);
        plan.add(&shortcut.modifiers, &shortcut.key, action);
    }
    plan
}
