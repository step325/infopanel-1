//! Elenco dei monitor con posizione, dimensione e scala DPI.

use windows::{
    Win32::{
        Foundation::{LPARAM, RECT},
        Graphics::Gdi::{
            EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO, MONITORINFOEXW,
        },
        UI::{
            HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI},
            WindowsAndMessaging::MONITORINFOF_PRIMARY,
        },
    },
    core::BOOL,
};

use crate::annota;

unsafe extern "system" fn uno(monitor: HMONITOR, _: HDC, _: *mut RECT, _: LPARAM) -> BOOL {
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    let puntatore = (&raw mut info).cast::<MONITORINFO>();
    // SAFETY: cbSize dichiara la struttura estesa, che vive per tutta la chiamata.
    if !unsafe { GetMonitorInfoW(monitor, puntatore) }.as_bool() {
        annota("ERRORE GetMonitorInfoW");
        return true.into();
    }
    let (mut dpi_x, mut dpi_y) = (0u32, 0u32);
    // SAFETY: i due puntatori indicano variabili locali.
    if let Err(errore) =
        unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) }
    {
        annota(format!("ERRORE GetDpiForMonitor: {errore}"));
    }
    let nome = String::from_utf16_lossy(&info.szDevice);
    let r = info.monitorInfo.rcMonitor;
    let principale = info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0;
    annota(format!(
        "monitor {}: posizione ({}, {}), {}x{} px, DPI {dpi_x} (scala {}%){}",
        nome.trim_end_matches('\0'),
        r.left,
        r.top,
        r.right - r.left,
        r.bottom - r.top,
        dpi_x * 100 / 96,
        if principale { ", principale" } else { "" }
    ));
    true.into()
}

/// Scrive nei risultati tutti i monitor collegati.
pub fn elenca() {
    // SAFETY: la funzione di richiamo è valida e non usa il parametro utente.
    if !unsafe { EnumDisplayMonitors(None, None, Some(uno), LPARAM(0)) }.as_bool() {
        annota("ERRORE EnumDisplayMonitors");
    }
}
