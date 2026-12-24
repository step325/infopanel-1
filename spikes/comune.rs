//! Parti comuni alle prove: cartella «risultati», file di testo, finestra di messaggio.

use std::{env, fs, io, io::Write, path::PathBuf};

#[link(name = "user32")]
unsafe extern "system" {
    fn MessageBoxW(finestra: isize, testo: *const u16, titolo: *const u16, tipo: u32) -> i32;
}

const ICONA_ERRORE: u32 = 0x10;
const ICONA_INFO: u32 = 0x40;
const IN_PRIMO_PIANO: u32 = 0x0001_0000;

/// Cartella «risultati» accanto all'eseguibile, creata se manca.
pub fn cartella_risultati() -> io::Result<PathBuf> {
    let eseguibile = env::current_exe()?;
    let base = eseguibile
        .parent()
        .ok_or_else(|| io::Error::other("eseguibile senza cartella"))?;
    let cartella = base.join("risultati");
    fs::create_dir_all(&cartella)?;
    Ok(cartella)
}

/// File di testo dei risultati: ogni riga è scritta subito, così resta anche dopo un crash.
pub struct Rapporto {
    percorso: PathBuf,
}

impl Rapporto {
    /// Crea (o svuota) il file nella cartella «risultati».
    pub fn nuovo(nome: &str) -> io::Result<Self> {
        let percorso = cartella_risultati()?.join(nome);
        fs::write(&percorso, "")?;
        Ok(Self { percorso })
    }

    /// Aggiunge una riga; se il file non si scrive, la riga finisce su stderr.
    pub fn riga(&self, testo: impl AsRef<str>) {
        let testo = testo.as_ref();
        let esito = fs::OpenOptions::new()
            .append(true)
            .open(&self.percorso)
            .and_then(|mut file| write!(file, "{testo}\r\n"));
        if let Err(errore) = esito {
            eprintln!("{testo} (non scritta: {errore})");
        }
    }
}

/// Finestra di messaggio di Windows; con `--silenzioso` scrive solo su stderr.
pub fn avviso(titolo: &str, testo: &str, errore: bool) {
    if env::args().any(|a| a == "--silenzioso") {
        eprintln!("{titolo}: {testo}");
        return;
    }
    let largo = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (testo, titolo) = (largo(testo), largo(titolo));
    let icona = if errore { ICONA_ERRORE } else { ICONA_INFO };
    // SAFETY: le due stringhe UTF-16 terminate da zero vivono fino al ritorno della chiamata.
    unsafe {
        MessageBoxW(0, testo.as_ptr(), titolo.as_ptr(), icona | IN_PRIMO_PIANO);
    }
}

/// Un panic viene scritto in «risultati» e mostrato a schermo, invece di sparire in silenzio.
pub fn segnala_panico(prova: &'static str) {
    std::panic::set_hook(Box::new(move |info| {
        let testo = format!("errore imprevisto: {info}");
        if let Ok(rapporto) = Rapporto::nuovo(&format!("{prova}-errore.txt")) {
            rapporto.riga(&testo);
        }
        avviso(prova, &testo, true);
    }));
}
