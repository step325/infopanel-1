//! Conteggio dei fotogrammi: media e minimo su finestre di un secondo.

use std::time::{Duration, Instant};

/// I primi secondi (apertura della finestra) non entrano nelle misure.
const AVVIO: Duration = Duration::from_secs(2);
const SECONDO: Duration = Duration::from_secs(1);

#[derive(Default)]
struct Conta {
    interfaccia: u32,
    tela: u32,
}

#[derive(Default)]
pub struct Misure {
    inizio: Option<Instant>,
    blocco: Option<Instant>,
    ultimo: Option<Instant>,
    in_corso: Conta,
    /// Fotogrammi al secondo (interfaccia, tela) di ogni finestra completata.
    secondi: Vec<(f32, f32)>,
    peggiore: Duration,
}

impl Misure {
    /// Registra un fotogramma dell'interfaccia e ritorna il tempo dall'apertura.
    pub fn fotogramma(&mut self) -> Duration {
        let ora = Instant::now();
        let trascorso = ora - *self.inizio.get_or_insert(ora);
        let precedente = self.ultimo.replace(ora);
        if trascorso < AVVIO {
            return trascorso;
        }
        if let Some(precedente) = precedente {
            self.peggiore = self.peggiore.max(ora - precedente);
        }
        let blocco = *self.blocco.get_or_insert(ora);
        let durata = ora - blocco;
        if durata >= SECONDO {
            let secondi = durata.as_secs_f32();
            self.secondi.push((
                self.in_corso.interfaccia as f32 / secondi,
                self.in_corso.tela as f32 / secondi,
            ));
            self.in_corso = Conta::default();
            self.blocco = Some(ora);
        }
        self.in_corso.interfaccia += 1;
        trascorso
    }

    /// Registra una rigenerazione dell'immagine della tela.
    pub fn tela(&mut self) {
        if self.blocco.is_some() {
            self.in_corso.tela += 1;
        }
    }

    pub fn in_diretta(&self) -> String {
        match self.secondi.last() {
            Some((ui, tela)) => format!("ora: interfaccia {ui:.0} FPS, tela {tela:.0} FPS"),
            None => "misura in avvio...".to_owned(),
        }
    }

    fn media_minimo(valori: impl Iterator<Item = f32>) -> (f32, f32) {
        let valori: Vec<f32> = valori.collect();
        let media = valori.iter().sum::<f32>() / valori.len().max(1) as f32;
        let minimo = valori.iter().copied().reduce(f32::min).unwrap_or(0.0);
        (media, minimo)
    }

    pub fn riassunto(&self) -> Vec<String> {
        let (ui, ui_min) = Self::media_minimo(self.secondi.iter().map(|s| s.0));
        let (tela, tela_min) = Self::media_minimo(self.secondi.iter().map(|s| s.1));
        vec![
            format!("interfaccia: media {ui:.1} FPS, minimo {ui_min:.1} FPS"),
            format!("tela 1920x480 (obiettivo 30): media {tela:.1} FPS, minimo {tela_min:.1} FPS"),
            format!(
                "fotogramma più lento: {} ms, secondi misurati: {}",
                self.peggiore.as_millis(),
                self.secondi.len()
            ),
        ]
    }
}
