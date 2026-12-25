//! The steps of the readme and of the checklist a tester would be stopped by: each must
//! start from the state the program is really in, and name what is really on the screen.

#![allow(clippy::unwrap_used)]

mod documents;

use documents::{checklist, readme};

/// The text of the step `number` of the checklist, up to the next title.
fn step(number: &str) -> String {
    let text = checklist();
    let title = format!("\n### {number}. ");
    let (_, after) = text.split_once(&title).unwrap();
    after.split("\n##").next().unwrap().to_owned()
}

/// The part of the readme under `title`, up to the two empty lines that end it.
fn part(title: &str) -> String {
    let text = readme();
    let (_, after) = text.split_once(&format!("\n{title}\n")).unwrap();
    after.split("\n\n\n").next().unwrap().to_owned()
}

#[test]
fn the_question_about_the_driver_is_announced_at_the_first_start() {
    // New settings read through the helper, so without PawnIO the first start asks.
    assert!(ip_model::Settings::default().sensors.libre_hardware_monitor);
    let (first, later, start) = (step("2"), step("21"), part("AVVIARE"));
    assert!(first.contains("PawnIO") && first.contains("**Cancel**"));
    assert!(start.contains("PawnIO") && start.contains("\"Cancel\""));
    assert!(later.contains("già acceso"));
    assert!(!later.contains("accendi **Enable LibreHardwareMonitor**,"));
}

#[test]
fn the_bundled_plugins_are_not_switched_on_again() {
    // With no `plugins.bin` they are on already: a click would turn them off.
    let text = step("30");
    assert!(!text.contains("accendi **Enabled**"));
    assert!(text.contains("**Enabled** sia acceso"));
}

#[test]
fn a_plugin_is_installed_after_its_releases_are_shown() {
    let text = step("32");
    let shown = text.find("**Show releases**").unwrap();
    assert!(shown < text.find("**Install**").unwrap());
    assert!(part("PLUGIN").contains("\"Show releases\""));
}

#[test]
fn the_numeric_fields_have_a_step_and_a_row_of_their_own() {
    let text = step("13 bis");
    for said in [
        "clicca subito altrove",
        "frecce",
        "tienine premuto",
        "cursore",
    ] {
        assert!(text.contains(said), "{said}");
    }
    assert!(checklist().contains("\n| 13 bis |"));
}

#[test]
fn the_readme_says_how_to_use_another_data_folder() {
    assert!(part("COMANDI (facoltativi)").contains("--data-dir "));
    assert!(part("AVVIO CON WINDOWS").contains("--data-dir"));
}
