//! Prova S1: Skia già compilata, collegata con cargo-xwin, disegna testo e scrive un PNG.

use std::{error::Error, fs, path::Path, process::ExitCode};

use skia_safe::{Color, EncodedImageFormat, Font, FontMgr, FontStyle, Paint, surfaces};

#[path = "../../comune.rs"]
mod comune;

const TESTO: &str = "CPU 42 °C — InfoPanel";

fn disegna(percorso: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let mut superficie = surfaces::raster_n32_premul((640, 200)).ok_or("superficie non creata")?;
    let tela = superficie.canvas();
    tela.clear(Color::from_argb(255, 24, 26, 32));

    let mut pennello = Paint::default();
    pennello.set_anti_alias(true);
    pennello.set_color(Color::from_argb(255, 80, 200, 120));
    tela.draw_circle((100, 100), 70.0, &pennello);

    let gestore = FontMgr::new();
    let carattere = gestore
        .match_family_style("Segoe UI", FontStyle::bold())
        .or_else(|| gestore.legacy_make_typeface(None, FontStyle::bold()))
        .ok_or("nessun font di sistema")?;
    let famiglia = carattere.family_name();
    let font = Font::from_typeface(carattere, 42.0);

    pennello.set_color(Color::WHITE);
    let (larghezza, _) = font.measure_str(TESTO, Some(&pennello));
    tela.draw_str(TESTO, (200, 115), &font, &pennello);

    let immagine = superficie.image_snapshot();
    let dati = immagine
        .encode(None, EncodedImageFormat::PNG, None)
        .ok_or("PNG non codificato")?;
    fs::write(percorso, dati.as_bytes())?;

    Ok(vec![
        format!("famiglie di font: {}", gestore.count_families()),
        format!("font usato: {famiglia}, larghezza del testo: {larghezza:.2} px"),
        format!("scritto {} ({} byte)", percorso.display(), dati.len()),
    ])
}

fn esegui() -> Result<String, Box<dyn Error>> {
    let cartella = comune::cartella_risultati()?;
    let rapporto = comune::Rapporto::nuovo("1-disegno.txt")?;
    match disegna(&cartella.join("1-disegno.png")) {
        Ok(righe) => {
            for riga in righe {
                println!("{riga}");
                rapporto.riga(riga);
            }
            Ok(format!("Fatto. Risultati in:\n{}", cartella.display()))
        }
        Err(errore) => {
            rapporto.riga(format!("errore: {errore}"));
            Err(errore)
        }
    }
}

fn main() -> ExitCode {
    comune::segnala_panico("1-disegno");
    match esegui() {
        Ok(testo) => {
            comune::avviso("Prova 1 - disegno", &testo, false);
            ExitCode::SUCCESS
        }
        Err(errore) => {
            eprintln!("errore: {errore}");
            comune::avviso("Prova 1 - disegno", &format!("Errore: {errore}"), true);
            ExitCode::FAILURE
        }
    }
}
