//! Pannello di proprietà con campi di tipi diversi.

use eframe::egui::{self, Color32};

const FONT: [&str; 4] = ["Segoe UI", "Arial", "Consolas", "Tahoma"];
const NUMERI: [&str; 8] = [
    "X",
    "Y",
    "Larghezza",
    "Altezza",
    "Rotazione",
    "Dimensione font",
    "Spessore",
    "Raggio",
];
const TESTI: [&str; 4] = ["Nome", "Sensore", "Unità", "Formato"];
const CASELLE: [&str; 4] = ["Visibile", "Grassetto", "Corsivo", "Ombra"];
const COLORI: [&str; 3] = ["Colore testo", "Colore sfondo", "Colore bordo"];

pub struct Proprieta {
    numeri: [f32; NUMERI.len()],
    testi: [String; TESTI.len()],
    caselle: [bool; CASELLE.len()],
    colori: [Color32; COLORI.len()],
    font: usize,
    opacita: f32,
}

impl Default for Proprieta {
    fn default() -> Self {
        Self {
            numeri: [10.0, 20.0, 300.0, 80.0, 0.0, 24.0, 2.0, 8.0],
            testi: ["Temperatura CPU", "CPU Package", "°C", "0.0"].map(str::to_owned),
            caselle: [true, false, false, true],
            colori: [
                Color32::WHITE,
                Color32::from_rgba_unmultiplied(30, 30, 60, 160),
                Color32::from_rgba_unmultiplied(80, 200, 120, 255),
            ],
            font: 0,
            opacita: 100.0,
        }
    }
}

fn riga(ui: &mut egui::Ui, nome: &str, campo: impl FnOnce(&mut egui::Ui)) {
    ui.label(nome);
    campo(ui);
    ui.end_row();
}

impl Proprieta {
    pub fn mostra(&mut self, ui: &mut egui::Ui) {
        ui.heading("Proprietà");
        egui::ScrollArea::vertical().show(ui, |ui| {
            egui::Grid::new("griglia").striped(true).show(ui, |ui| {
                for (nome, v) in TESTI.iter().zip(&mut self.testi) {
                    riga(ui, nome, |ui| {
                        ui.text_edit_singleline(v);
                    });
                }
                for (nome, v) in NUMERI.iter().zip(&mut self.numeri) {
                    riga(ui, nome, |ui| {
                        ui.add(egui::DragValue::new(v));
                    });
                }
                for (nome, v) in CASELLE.iter().zip(&mut self.caselle) {
                    riga(ui, nome, |ui| {
                        ui.checkbox(v, "");
                    });
                }
                for (nome, v) in COLORI.iter().zip(&mut self.colori) {
                    riga(ui, nome, |ui| {
                        ui.color_edit_button_srgba(v);
                    });
                }
                riga(ui, "Font", |ui| {
                    egui::ComboBox::from_id_salt("font").show_index(
                        ui,
                        &mut self.font,
                        FONT.len(),
                        |i| FONT[i],
                    );
                });
                riga(ui, "Opacità", |ui| {
                    ui.add(egui::Slider::new(&mut self.opacita, 0.0..=100.0));
                });
            });
        });
    }
}
