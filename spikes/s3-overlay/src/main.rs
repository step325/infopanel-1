//! Prova S3: finestra a strati con trasparenza per pixel (UpdateLayeredWindow).
#![windows_subsystem = "windows"]

use std::{
    process::ExitCode,
    sync::{
        OnceLock,
        atomic::{AtomicU32, Ordering},
    },
};

use windows::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, WPARAM},
    UI::{
        HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext},
        Input::KeyboardAndMouse::{ReleaseCapture, VK_ESCAPE},
        WindowsAndMessaging::*,
    },
};

#[path = "../../comune.rs"]
mod comune;
mod disegno;
mod finestra;
mod monitor;

use comune::Rapporto;

pub static RAPPORTO: OnceLock<Rapporto> = OnceLock::new();
static CLIC: AtomicU32 = AtomicU32::new(0);

/// Scrive una riga nei risultati da qualsiasi punto del programma.
pub fn annota(testo: impl AsRef<str>) {
    if let Some(rapporto) = RAPPORTO.get() {
        rapporto.riga(testo);
    }
}

fn clic(hwnd: HWND, posizione: LPARAM) {
    let n = CLIC.fetch_add(1, Ordering::Relaxed) + 1;
    let (x, y) = (posizione.0 as i16, (posizione.0 >> 16) as i16);
    annota(format!(
        "clic {n} ricevuto nel punto ({x}, {y}) della finestra"
    ));
    if let Err(errore) = disegno::aggiorna(hwnd, n) {
        annota(format!("ERRORE ridisegno: {errore}"));
    }
    // SAFETY: hwnd è la finestra di questo thread; il messaggio avvia il trascinamento di sistema.
    unsafe {
        if let Err(errore) = ReleaseCapture() {
            annota(format!("ERRORE ReleaseCapture: {errore}"));
        }
        SendMessageW(
            hwnd,
            WM_NCLBUTTONDOWN,
            Some(WPARAM(HTCAPTION as usize)),
            Some(LPARAM(0)),
        );
    }
}

fn chiudi(hwnd: HWND, motivo: &str) {
    annota(format!("chiusura: {motivo}"));
    // SAFETY: hwnd è la finestra di questo thread.
    if let Err(errore) = unsafe { DestroyWindow(hwnd) } {
        annota(format!("ERRORE DestroyWindow: {errore}"));
    }
}

unsafe extern "system" fn procedura(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_LBUTTONDOWN => clic(h, l),
        WM_KEYDOWN if w.0 == usize::from(VK_ESCAPE.0) => chiudi(h, "tasto Esc"),
        WM_TIMER => chiudi(h, "60 secondi trascorsi"),
        WM_EXITSIZEMOVE => finestra::annota_posizione(h),
        WM_DPICHANGED => annota(format!("DPI della finestra cambiato: {}", w.0 & 0xffff)),
        // SAFETY: chiamata standard nel thread della finestra.
        WM_DESTROY => unsafe { PostQuitMessage(0) },
        // SAFETY: inoltro dei parametri ricevuti dal sistema.
        _ => return unsafe { DefWindowProcW(h, msg, w, l) },
    }
    LRESULT(0)
}

fn main() -> ExitCode {
    comune::segnala_panico("2-overlay");
    let titolo = "Prova 2 - overlay";
    match Rapporto::nuovo("2-overlay.txt") {
        Ok(rapporto) => RAPPORTO.get_or_init(|| rapporto),
        Err(errore) => {
            comune::avviso(
                titolo,
                &format!("Non riesco a scrivere i risultati: {errore}"),
                true,
            );
            return ExitCode::FAILURE;
        }
    };
    // SAFETY: chiamata senza puntatori, prima di creare finestre.
    if let Err(errore) =
        unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) }
    {
        annota(format!("ERRORE SetProcessDpiAwarenessContext: {errore}"));
    }
    monitor::elenca();
    let esito = finestra::esegui();
    let n = CLIC.load(Ordering::Relaxed);
    annota(format!("clic ricevuti in totale: {n}"));
    match esito {
        Ok(()) => {
            comune::avviso(
                titolo,
                &format!("Fatto. Clic ricevuti dal cerchio: {n}"),
                false,
            );
            ExitCode::SUCCESS
        }
        Err(errore) => {
            annota(format!("ERRORE: {errore}"));
            comune::avviso(titolo, &format!("Errore: {errore}"), true);
            ExitCode::FAILURE
        }
    }
}
