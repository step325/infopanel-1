//! Prova S1: Skia già compilata, collegata con cargo-xwin, disegna testo e scrive un PNG.

use std::{env, error::Error, fs, process::ExitCode};

use skia_safe::{surfaces, Color, EncodedImageFormat, Font, FontMgr, FontStyle, Paint};

const TESTO: &str = "CPU 42 °C — InfoPanel";

fn disegna(percorso: &str) -> Result<(), Box<dyn Error>> {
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

    println!("famiglie di font: {}", gestore.count_families());
    println!("font usato: {famiglia}, larghezza del testo: {larghezza:.2} px");
    println!("scritto {percorso} ({} byte)", dati.len());
    Ok(())
}

fn main() -> ExitCode {
    let percorso = env::args().nth(1).unwrap_or_else(|| "s1.png".to_owned());
    match disegna(&percorso) {
        Ok(()) => ExitCode::SUCCESS,
        Err(errore) => {
            eprintln!("errore: {errore}");
            ExitCode::FAILURE
        }
    }
}
