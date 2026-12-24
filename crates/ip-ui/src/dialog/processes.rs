//! The list of running processes (`ProcessPickerControl.xaml.cs`) and the button that
//! adds one to the triggers of a profile. The expected values of the tests come from
//! `tools/oracle/ui-profiles`.

use std::collections::HashSet;

use eframe::egui::{self, ScrollArea, TextEdit, Ui};
use ip_dotnet::to_upper;
use ip_model::Guid;

use crate::text::{dialogs, profiles as text};

/// The open picker of one profile.
pub(crate) struct Picker {
    pub profile: Guid,
    all: Vec<String>,
    filter: String,
    chosen: Option<String>,
}

/// `StringComparer.OrdinalIgnoreCase`.
fn folded(name: &str) -> String {
    to_upper(name, "")
}

/// Each name once, without the empty ones, in ordinal order without case.
fn listed(running: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut names: Vec<String> = running
        .into_iter()
        .filter(|name| !name.trim().is_empty() && seen.insert(folded(name)))
        .collect();
    names.sort_by_cached_key(|name| folded(name));
    names
}

/// Those holding the filter, without regard to case or surrounding blanks.
fn filtered<'a>(all: &'a [String], filter: &str) -> impl Iterator<Item = &'a String> {
    let wanted = folded(filter.trim());
    all.iter()
        .filter(move |name| folded(name).contains(&wanted))
}

/// The triggers with `process` added (`ProfilesPage.xaml.cs`, `AppendTriggerProcessName`).
pub(crate) fn append(current: Option<&str>, process: &str) -> String {
    match current.map(str::trim).filter(|text| !text.is_empty()) {
        Some(existing) => format!("{existing}, {process}"),
        None => process.to_owned(),
    }
}

/// What the user did with the picker.
pub(crate) enum Picked {
    Open,
    Cancelled,
    Process(String),
}

impl Picker {
    pub(crate) fn new(profile: Guid, running: Vec<String>) -> Self {
        Self {
            profile,
            all: listed(running),
            filter: String::new(),
            chosen: None,
        }
    }

    fn list(&mut self, ui: &mut Ui) -> bool {
        let mut activated = false;
        ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
            for name in filtered(&self.all, &self.filter) {
                let selected = self.chosen.as_ref() == Some(name);
                let row = ui.selectable_label(selected, name);
                if row.clicked() {
                    self.chosen = Some(name.clone());
                }
                activated |= row.double_clicked();
            }
        });
        activated
    }

    pub(crate) fn show(&mut self, ui: &mut Ui) -> Picked {
        ui.heading(text::PICKER_TITLE);
        ui.label(text::PICKER_HINT);
        let label = ui.label(text::FILTER).id;
        ui.add(TextEdit::singleline(&mut self.filter))
            .labelled_by(label);
        let activated = self.list(ui);
        let mut answer = Picked::Open;
        ui.horizontal(|ui| {
            let ready = self.chosen.is_some();
            let ok = ui.add_enabled(ready, egui::Button::new(dialogs::OK));
            if ok.clicked() {
                answer = self.chosen.clone().map_or(Picked::Open, Picked::Process);
            }
            if ui.button(dialogs::CANCEL).clicked() {
                answer = Picked::Cancelled;
            }
        });
        match self.chosen.clone().filter(|_| activated) {
            Some(name) => Picked::Process(name),
            None => answer,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{append, filtered, listed};

    fn running() -> Vec<String> {
        [
            "chrome", "Explorer", "explorer", "  ", "", "_helper", "Zed", "abc", "ABD", "steam",
            "éclair", "Code",
        ]
        .map(str::to_owned)
        .to_vec()
    }

    /// Observed with the oracle.
    #[test]
    fn names_are_listed_and_filtered_as_the_original_does() {
        let all = listed(running());
        let expected = [
            "abc", "ABD", "chrome", "Code", "Explorer", "steam", "Zed", "_helper", "éclair",
        ];
        assert_eq!(all, expected);
        let with = |filter| filtered(&all, filter).collect::<Vec<_>>();
        assert_eq!(with(""), expected.iter().collect::<Vec<_>>());
        assert_eq!(with("  ex "), ["Explorer"]);
        assert_eq!(
            with("E"),
            ["chrome", "Code", "Explorer", "steam", "Zed", "_helper"]
        );
        assert_eq!(with("É"), ["éclair"]);
        assert!(with("nothing").is_empty());
    }

    /// Observed with the oracle.
    #[test]
    fn a_process_is_appended_as_the_original_does() {
        for (current, expected) in [
            (None, "chrome"),
            (Some(""), "chrome"),
            (Some("   "), "chrome"),
            (Some("game.exe"), "game.exe, chrome"),
            (Some("  a, b  "), "a, b, chrome"),
            (Some("a,"), "a,, chrome"),
        ] {
            assert_eq!(append(current, "chrome"), expected, "{current:?}");
        }
    }
}
