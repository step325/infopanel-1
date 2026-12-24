//! The global hotkeys of the settings (`GlobalHotkeyService.cs`): registered by the
//! system thread, again when they change; those Windows refused are told to the page;
//! and what each does when pressed. They are released when the system thread ends.

use std::time::Instant;

use ip_model::{Guid, Key, Listed, Modifiers, Profile, Settings, Shortcut};
use ip_platform::{
    HotkeyAction, HotkeyPlan, Refused, STOPWATCH_PLUGIN_ID, hotkey_plan, modifier_bits,
    switch_profile, virtual_key,
};
use ip_ui::AppState;

use super::{Program, SOURCE};

/// The `MOD_` flags of what is held down: Alt, Control, Shift and Win.
const HELD: u32 = 0x000F;

/// What the system thread was given.
#[derive(Debug, Default)]
pub(super) struct Hotkeys {
    sent: Option<HotkeyPlan>,
    /// Registrations not answered yet.
    waiting: u32,
}

/// Every combination the settings hold.
fn shortcuts(settings: &Settings) -> impl Iterator<Item = Shortcut> + '_ {
    let bindings = settings.hotkey_bindings.iter().filter_map(Listed::known);
    let panels = bindings.map(|binding| Shortcut {
        modifiers: binding.modifier_keys.clone(),
        key: binding.key.clone(),
    });
    let watch = &settings.stopwatch;
    panels.chain([&watch.start, &watch.stop, &watch.reset].map(Shortcut::clone))
}

/// The flags and the code Windows was asked for, for a combination it can be asked for.
fn chord(shortcut: &Shortcut) -> Option<(u32, u32)> {
    let modifiers = Modifiers::from_xml(&shortcut.modifiers)?;
    let key = Key::from_xml(&shortcut.key)?;
    Some((modifier_bits(modifiers), u32::from(virtual_key(key))))
}

/// The combinations of the settings that are among the refused ones.
fn refused_shortcuts(settings: &Settings, refused: &[Refused]) -> Vec<Shortcut> {
    let of = |shortcut: &Shortcut| {
        chord(shortcut).is_some_and(|wanted| {
            let mut asked = refused.iter().map(|refused| &refused.hotkey);
            asked.any(|hotkey| (hotkey.modifiers & HELD, hotkey.virtual_key) == wanted)
        })
    };
    shortcuts(settings).filter(of).collect()
}

impl Program {
    /// Registers the hotkeys again when those of the settings have changed, or when the
    /// user has just saved one that no registration has answered for.
    pub(super) fn run_hotkeys(&mut self, state: &AppState) {
        let Some(thread) = &self.system.thread else {
            return;
        };
        let settings = &state.settings;
        let plan = hotkey_plan(&settings.hotkey_bindings, &settings.stopwatch);
        let hotkeys = &mut self.system.hotkeys;
        let saved_again = hotkeys.waiting == 0 && state.hotkey_awaiting_answer();
        if !saved_again && hotkeys.sent.as_ref() == Some(&plan) {
            return;
        }
        for skipped in &plan.skipped {
            let (modifiers, name) = (&skipped.modifiers, &skipped.name);
            let why = skipped.reason;
            let said = format!("hotkey {modifiers} {name} not registered: {why:?}");
            self.log.warning(SOURCE, &said);
        }
        // A thread that is gone never answers: counted all the same, so that the same
        // registration is not asked again at every round.
        hotkeys.waiting += 1;
        if let Err(error) = thread.set_hotkeys(plan.hotkeys.clone()) {
            let said = format!("hotkeys not registered: {error}");
            self.log.warning(SOURCE, &said);
        }
        hotkeys.sent = Some(plan);
    }

    /// The system thread has registered; the page is told once the last registration
    /// asked is answered.
    pub(super) fn hotkeys_answered(&mut self, state: &mut AppState, refused: &[Refused]) {
        for Refused { hotkey, code } in refused {
            let (held, virtual_code) = (hotkey.modifiers & HELD, hotkey.virtual_key);
            let said = format!(
                "hotkey (modifiers {held:#x}, code {virtual_code:#x}) refused by Windows, \
                 error {code}: the combination may be taken"
            );
            self.log.warning(SOURCE, &said);
        }
        let hotkeys = &mut self.system.hotkeys;
        hotkeys.waiting = hotkeys.waiting.saturating_sub(1);
        if hotkeys.waiting == 0 {
            state.hotkeys_registered(&refused_shortcuts(&state.settings, refused));
        }
    }

    /// What a hotkey does (`GlobalHotkeyService.cs:207-235`).
    pub(super) fn hotkey_pressed(&mut self, state: &mut AppState, action: HotkeyAction) {
        match action {
            HotkeyAction::Stopwatch(action) => {
                self.plugin_shortcut(STOPWATCH_PLUGIN_ID, action.method());
            }
            HotkeyAction::ShowProfile {
                device_type,
                device_id,
                profile,
            } => self.show_on_panel(state, (&device_type, &device_id), profile),
        }
    }

    /// The panel takes the profile in its saved settings, which it follows while on.
    fn show_on_panel(&mut self, state: &mut AppState, panel: (&str, &str), profile: Guid) {
        let (family, id) = panel;
        let profiles: Vec<Profile> = state.known_profiles().cloned().collect();
        let devices = &mut state.settings.devices;
        match switch_profile(devices, &profiles, family, id, profile) {
            Ok(()) => {
                self.settings_save.touch(Instant::now());
                let said = format!("hotkey: {family} {id} shows the profile {profile}");
                self.log.info(SOURCE, &said);
            }
            Err(error) => {
                let said = format!("hotkey of {family} {id}: {error}");
                self.log.warning(SOURCE, &said);
            }
        }
    }
}
