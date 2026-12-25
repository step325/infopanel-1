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

/// `text` on one line, whatever its wrapping.
fn flat(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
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
    let commands = part("COMANDI (facoltativi)");
    assert!(commands.contains(r"--data-dir C:\infopanel-dati"));
    let said = flat(&commands);
    assert!(said.contains("una cartella che non esiste ancora: la crea il programma"));
    assert!(said.contains("ci copia i dati dell'originale"));
    assert!(part("AVVIO CON WINDOWS").contains("--data-dir"));
}

#[test]
fn the_console_window_is_said_to_go_away_by_itself() {
    let start = flat(&part("AVVIARE"));
    assert!(!start.contains("chiuderla chiude il programma"));
    assert!(start.contains("per un attimo") && start.contains("si chiude da sola"));
    assert!(start.contains("da un terminale") && start.contains("già aperto come amministratore"));
}

#[test]
fn an_old_driver_is_told_apart_in_the_readme_and_in_the_checklist() {
    let (start, step) = (part("AVVIARE"), step("21"));
    for text in [start, step] {
        assert!(text.contains("«PawniO is outdated»"), "{text}");
    }
    assert!(self::step("21").contains("annota la versione"));
}

#[test]
fn no_black_window_stays_once_the_program_is_by_the_clock() {
    let text = step("30");
    assert!(text.contains("nessuna finestra nera"));
    assert!(text.contains("vicino all'orologio"));
}

#[test]
fn the_readme_tells_what_would_stop_a_user() {
    let text = flat(&readme());
    for said in [
        "si spegne da solo",
        "può togliere l'avvio con Windows",
        "torna da solo al successivo avvio normale del programma",
        "impostazioni rovinato, invece, riaccendi l'interruttore",
        "un fumetto vicino all'orologio",
        "che inizia con crash-",
        "Nel catalogo dei plugin non ci sono le icone",
        "finestra per scegliere un file",
        "mette da parte",
        ".bmp e .ico",
        "giunzion",
        "riquadro vuoto",
    ] {
        assert!(text.contains(said), "{said}");
    }
}

#[test]
fn the_logs_are_read_before_they_are_sent() {
    let text = flat(&part("SE QUALCOSA NON VA: MANDARCI I LOG"));
    assert!(text.contains("non può riconoscerle tutte"));
    assert!(text.contains("cancellala dal file prima di mandarlo"));
}
