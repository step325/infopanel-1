//! Albero da 2.000 voci e tela 1920x480 rigenerata 30 volte al secondo.

use std::time::{Duration, Instant};

use eframe::egui;

const GRUPPI: usize = 40;
const VOCI: usize = 50;
const LARGO: usize = 1920;
const ALTO: usize = 480;
const PASSO: Duration = Duration::from_nanos(1_000_000_000 / 30);

pub fn albero(ui: &mut egui::Ui) {
    ui.heading(format!("Albero: {} voci", GRUPPI * VOCI));
    egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            for gruppo in 0..GRUPPI {
                egui::CollapsingHeader::new(format!("Gruppo {}", gruppo + 1))
                    .default_open(true)
                    .show(ui, |ui| {
                        for voce in 0..VOCI {
                            ui.label(format!("Sensore {}.{}", gruppo + 1, voce + 1));
                        }
                    });
            }
        });
}

#[derive(Default)]
pub struct Tela {
    immagine: Option<egui::TextureHandle>,
    prossima: Option<Instant>,
    numero: usize,
}

fn disegna(numero: usize) -> egui::ColorImage {
    let barra = (numero * 16) % LARGO;
    let pixel = (0..LARGO * ALTO)
        .map(|i| {
            let (x, y) = (i % LARGO, i / LARGO);
            if x.abs_diff(barra) < 24 {
                egui::Color32::WHITE
            } else {
                let rosso = ((x + numero * 8) % 256) as u8;
                let verde = ((y + numero * 4) % 256) as u8;
                egui::Color32::from_rgb(rosso, verde, 120)
            }
        })
        .collect();
    egui::ColorImage::new([LARGO, ALTO], pixel)
}

impl Tela {
    /// Rigenera l'immagine se sono passati 1/30 di secondo; ritorna vero se l'ha fatto.
    pub fn aggiorna(&mut self, ctx: &egui::Context) -> bool {
        let ora = Instant::now();
        let prevista = *self.prossima.get_or_insert(ora);
        if ora < prevista {
            return false;
        }
        // Se si è rimasti indietro si riparte da adesso, senza recuperare a raffica.
        let seguente = prevista + PASSO;
        self.prossima = Some(if seguente < ora {
            ora + PASSO
        } else {
            seguente
        });
        self.numero += 1;
        let immagine = disegna(self.numero);
        match &mut self.immagine {
            Some(tessitura) => tessitura.set(immagine, egui::TextureOptions::LINEAR),
            None => {
                let tessitura = ctx.load_texture("tela", immagine, egui::TextureOptions::LINEAR);
                self.immagine = Some(tessitura);
            }
        }
        true
    }

    pub fn mostra(&self, ui: &mut egui::Ui) {
        ui.heading("Tela 1920x480");
        if let Some(tessitura) = &self.immagine {
            let largo = ui.available_width();
            let misura = egui::vec2(largo, largo * ALTO as f32 / LARGO as f32);
            ui.image(egui::load::SizedTexture::new(tessitura.id(), misura));
        }
    }
}
