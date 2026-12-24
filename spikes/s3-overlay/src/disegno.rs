//! Cerchio sfumato in un DIB BGRA premoltiplicato, consegnato con UpdateLayeredWindow.

use windows::{
    Win32::{
        Foundation::{COLORREF, HWND, POINT, RECT, SIZE},
        Graphics::Gdi::*,
        UI::{
            HiDpi::GetDpiForWindow,
            WindowsAndMessaging::{
                GetSystemMetrics, GetWindowRect, IsWindowVisible, SM_CXSCREEN, SM_CYSCREEN,
                ULW_ALPHA, UpdateLayeredWindow,
            },
        },
    },
    core::{Error, Result},
};

/// Colori (B, G, R) che si alternano a ogni clic.
const COLORI: [[u8; 3]; 3] = [[120, 200, 80], [230, 140, 60], [60, 120, 240]];

fn riempi(pixel: &mut [u8], lato: usize, colore: [u8; 3]) {
    let centro = lato as f32 / 2.0;
    let raggio = lato as f32 * 0.36;
    let sfumatura = lato as f32 * 0.12;
    for (i, p) in pixel.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let dx = (i % lato) as f32 + 0.5 - centro;
        let dy = (i / lato) as f32 + 0.5 - centro;
        let distanza = (dx * dx + dy * dy).sqrt();
        let alfa = ((raggio + sfumatura / 2.0 - distanza) / sfumatura).clamp(0.0, 1.0);
        for (canale, valore) in p.iter_mut().zip(colore) {
            *canale = (f32::from(valore) * alfa).round() as u8;
        }
        p[3] = (255.0 * alfa).round() as u8;
    }
}

/// Posizione: quella attuale se la finestra è visibile, altrimenti il centro dello schermo.
fn origine(hwnd: HWND, lato: i32) -> Result<POINT> {
    // SAFETY: chiamate senza effetti sulla memoria oltre a `r`.
    unsafe {
        if IsWindowVisible(hwnd).as_bool() {
            let mut r = RECT::default();
            GetWindowRect(hwnd, &mut r)?;
            return Ok(POINT {
                x: r.left,
                y: r.top,
            });
        }
        Ok(POINT {
            x: (GetSystemMetrics(SM_CXSCREEN) - lato) / 2,
            y: (GetSystemMetrics(SM_CYSCREEN) - lato) / 2,
        })
    }
}

fn consegna(hwnd: HWND, memoria: HDC, lato: i32) -> Result<()> {
    let posizione = origine(hwnd, lato)?;
    let dimensione = SIZE { cx: lato, cy: lato };
    let sorgente = POINT::default();
    let fusione = BLENDFUNCTION {
        BlendOp: AC_SRC_OVER as u8,
        BlendFlags: 0,
        SourceConstantAlpha: 255,
        AlphaFormat: AC_SRC_ALPHA as u8,
    };
    // SAFETY: tutti i puntatori indicano variabili locali vive durante la chiamata.
    unsafe {
        UpdateLayeredWindow(
            hwnd,
            None,
            Some(&posizione),
            Some(&dimensione),
            Some(memoria),
            Some(&sorgente),
            COLORREF(0),
            Some(&fusione),
            ULW_ALPHA,
        )
    }
}

/// Ridisegna l'intera finestra; il colore dipende dal numero di clic.
pub fn aggiorna(hwnd: HWND, clic: u32) -> Result<()> {
    // SAFETY: il DIB è lato*lato*4 byte, dall'alto in basso, e la fetta non esce da quella misura.
    // Bitmap e DC vengono rilasciati prima del ritorno.
    unsafe {
        let dpi = GetDpiForWindow(hwnd).max(96) as i32;
        let lato = 320 * dpi / 96;
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: lato,
                biHeight: -lato,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let memoria = CreateCompatibleDC(None);
        if memoria.is_invalid() {
            return Err(Error::from_thread());
        }
        let mut dati = std::ptr::null_mut();
        let esito =
            CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut dati, None, 0).and_then(|bitmap| {
                let lunghezza = (lato * lato * 4) as usize;
                let pixel = std::slice::from_raw_parts_mut(dati.cast::<u8>(), lunghezza);
                riempi(pixel, lato as usize, COLORI[clic as usize % COLORI.len()]);
                let precedente = SelectObject(memoria, bitmap.into());
                let esito = consegna(hwnd, memoria, lato);
                SelectObject(memoria, precedente);
                if !DeleteObject(bitmap.into()).as_bool() {
                    crate::annota("ERRORE DeleteObject");
                }
                esito
            });
        if !DeleteDC(memoria).as_bool() {
            crate::annota("ERRORE DeleteDC");
        }
        esito
    }
}
