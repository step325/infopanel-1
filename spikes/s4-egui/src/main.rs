//! Prova S4: eframe con renderer glow, proprietà, albero da 2.000 voci, tela a 30 FPS.
#![windows_subsystem = "windows"]

use std::{process::ExitCode, sync::Arc, time::Duration};

use eframe::{egui, glow::HasContext};

#[path = "../../comune.rs"]
mod comune;
mod contenuti;
mod misure;
mod proprieta;

use comune::Rapporto;

const DURATA: Duration = Duration::from_secs(30);
const MISURA: Duration = Duration::from_secs(20);
const TITOLO: &str = "Prova 3 - interfaccia";

struct Prova {
    rapporto: Arc<Rapporto>,
    scheda: String,
    proprieta: proprieta::Proprieta,
    tela: contenuti::Tela,
    misure: misure::Misure,
    /// Riassunto fissato a 20 secondi: a schermo resta uguale a quello del file.
    esito: Option<String>,
}

/// Nome della scheda grafica e versione di OpenGL lette dal contesto glow.
fn scheda_grafica(cc: &eframe::CreationContext<'_>) -> String {
    let Some(gl) = cc.gl.as_ref() else {
        return "contesto OpenGL assente".to_owned();
    };
    // SAFETY: contesto corrente durante la creazione dell'app; sono stringhe standard di OpenGL.
    unsafe {
        format!(
            "scheda grafica: {} ({})\nversione OpenGL: {}",
            gl.get_parameter_string(eframe::glow::RENDERER),
            gl.get_parameter_string(eframe::glow::VENDOR),
            gl.get_parameter_string(eframe::glow::VERSION)
        )
    }
}

impl Prova {
    fn scrivi_misure(&mut self, ctx: &egui::Context) {
        if self.esito.is_some() {
            return;
        }
        let dimensione = ctx.content_rect().size();
        self.rapporto.riga(format!(
            "finestra: {:.0}x{:.0} punti, scala {}",
            dimensione.x,
            dimensione.y,
            ctx.pixels_per_point()
        ));
        let riassunto = self.misure.riassunto();
        for riga in &riassunto {
            self.rapporto.riga(riga);
        }
        self.esito = Some(riassunto.join("\n"));
    }
}

impl eframe::App for Prova {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let trascorso = self.misure.fotogramma();
        if self.tela.aggiorna(&ctx) {
            self.misure.tela();
        }
        if trascorso >= MISURA {
            self.scrivi_misure(&ctx);
        }
        if trascorso >= DURATA {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        egui::Panel::top("stato").show(ui, |ui| {
            let resto = DURATA.saturating_sub(trascorso).as_secs();
            ui.heading(format!("La finestra si chiude da sola tra {resto} secondi"));
            ui.label(&self.scheda);
            ui.label(self.misure.in_diretta());
            if let Some(esito) = &self.esito {
                ui.strong(esito);
            }
        });
        egui::Panel::left("proprieta")
            .default_size(340.0)
            .show(ui, |ui| self.proprieta.mostra(ui));
        egui::Panel::right("albero")
            .default_size(240.0)
            .show(ui, contenuti::albero);
        egui::CentralPanel::default().show(ui, |ui| self.tela.mostra(ui));
        // Ridisegno continuo: misura quanto regge l'interfaccia, non solo la tela.
        ctx.request_repaint();
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.esito.is_none() {
            self.rapporto
                .riga("chiusa prima dei 20 secondi: misure parziali");
            for riga in self.misure.riassunto() {
                self.rapporto.riga(riga);
            }
        }
        self.rapporto.riga("fine");
    }
}

fn main() -> ExitCode {
    comune::segnala_panico("3-interfaccia");
    let rapporto = match Rapporto::nuovo("3-interfaccia.txt") {
        Ok(rapporto) => Arc::new(rapporto),
        Err(errore) => {
            comune::avviso(
                TITOLO,
                &format!("Non riesco a scrivere i risultati: {errore}"),
                true,
            );
            return ExitCode::FAILURE;
        }
    };
    let opzioni = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1280.0, 800.0]),
        ..Default::default()
    };
    let per_app = Arc::clone(&rapporto);
    let esito = eframe::run_native(
        TITOLO,
        opzioni,
        Box::new(move |cc| {
            let scheda = scheda_grafica(cc);
            per_app.riga(scheda.replace('\n', "\r\n"));
            Ok(Box::new(Prova {
                rapporto: per_app,
                scheda,
                proprieta: proprieta::Proprieta::default(),
                tela: contenuti::Tela::default(),
                misure: misure::Misure::default(),
                esito: None,
            }))
        }),
    );
    match esito {
        Ok(()) => ExitCode::SUCCESS,
        Err(errore) => {
            rapporto.riga(format!("ERRORE: la finestra non si apre: {errore}"));
            comune::avviso(TITOLO, &format!("La finestra non si apre: {errore}"), true);
            ExitCode::FAILURE
        }
    }
}
