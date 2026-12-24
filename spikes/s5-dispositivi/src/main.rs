//! Prova S5: elenca dispositivi USB, HID e porte seriali con i loro driver.
#![windows_subsystem = "windows"]

use std::process::ExitCode;

#[path = "../../comune.rs"]
mod comune;
mod driver;
mod elenchi;

const TITOLO: &str = "Prova 4 - dispositivi";

/// Testo facoltativo, con un trattino quando manca.
pub fn o_trattino(valore: Option<&str>) -> &str {
    valore.unwrap_or("-")
}

fn main() -> ExitCode {
    comune::segnala_panico("4-dispositivi");
    let rapporto = match comune::Rapporto::nuovo("dispositivi.txt") {
        Ok(rapporto) => rapporto,
        Err(errore) => {
            comune::avviso(
                TITOLO,
                &format!("Non riesco a scrivere i risultati: {errore}"),
                true,
            );
            return ExitCode::FAILURE;
        }
    };
    let mut errori = 0;
    let sezioni: [(&str, elenchi::Sezione); 4] = [
        ("USB (nusb)", elenchi::usb),
        ("HID (hidapi)", elenchi::hid),
        ("Porte seriali (serialport)", elenchi::seriali),
        ("Driver di ogni nodo USB (Windows)", driver::nodi_usb),
    ];
    for (nome, elenca) in sezioni {
        rapporto.riga(format!("\r\n===== {nome} ====="));
        match elenca(&rapporto) {
            Ok(n) => rapporto.riga(format!("totale: {n}")),
            Err(errore) => {
                errori += 1;
                rapporto.riga(format!("ERRORE: {errore}"));
            }
        }
    }
    if errori == 0 {
        comune::avviso(
            TITOLO,
            "Fatto. L'elenco è in risultati\\dispositivi.txt",
            false,
        );
        ExitCode::SUCCESS
    } else {
        let testo = format!("Fatto con {errori} errori: rimandaci comunque la cartella risultati.");
        comune::avviso(TITOLO, &testo, true);
        ExitCode::FAILURE
    }
}
