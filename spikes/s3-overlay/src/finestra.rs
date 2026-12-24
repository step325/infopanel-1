//! Creazione della finestra a strati e ciclo dei messaggi.

use windows::{
    Win32::{
        Foundation::{HWND, RECT},
        System::LibraryLoader::GetModuleHandleW,
        UI::{Input::KeyboardAndMouse::SetFocus, WindowsAndMessaging::*},
    },
    core::{Result, w},
};

use crate::{annota, disegno, procedura};

pub fn annota_posizione(hwnd: HWND) {
    let mut r = RECT::default();
    // SAFETY: r vive per tutta la chiamata.
    match unsafe { GetWindowRect(hwnd, &mut r) } {
        Ok(()) => annota(format!(
            "finestra in ({}, {}), {}x{} px",
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top
        )),
        Err(errore) => annota(format!("ERRORE GetWindowRect: {errore}")),
    }
}

fn crea() -> Result<HWND> {
    // SAFETY: la classe punta a `procedura`, valida per tutta la vita del processo.
    unsafe {
        let istanza = GetModuleHandleW(None)?.into();
        let classe = WNDCLASSW {
            hInstance: istanza,
            lpszClassName: w!("ProvaOverlay"),
            lpfnWndProc: Some(procedura),
            hCursor: LoadCursorW(None, IDC_HAND)?,
            ..Default::default()
        };
        if RegisterClassW(&classe) == 0 {
            return Err(windows::core::Error::from_thread());
        }
        CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            classe.lpszClassName,
            w!("Prova overlay"),
            WS_POPUP,
            0,
            0,
            1,
            1,
            None,
            None,
            Some(istanza),
            None,
        )
    }
}

/// Mostra l'overlay e ritorna quando la finestra viene chiusa.
pub fn esegui() -> Result<()> {
    let hwnd = crea()?;
    disegno::aggiorna(hwnd, 0)?;
    // SAFETY: hwnd è appena stata creata in questo thread; `messaggio` vive nel ciclo.
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
        if !SetForegroundWindow(hwnd).as_bool() {
            annota("nota: Windows non ha dato il primo piano (Esc dopo un clic sul cerchio)");
        }
        if let Err(errore) = SetFocus(Some(hwnd)) {
            annota(format!("nota: SetFocus: {errore}"));
        }
        if SetTimer(Some(hwnd), 1, 60_000, None) == 0 {
            annota("ERRORE SetTimer: la chiusura dopo 60 secondi non funziona");
        }
        annota_posizione(hwnd);
        let mut messaggio = MSG::default();
        loop {
            match GetMessageW(&mut messaggio, None, 0, 0).0 {
                0 => break,
                -1 => return Err(windows::core::Error::from_thread()),
                _ => {
                    let _ = TranslateMessage(&messaggio);
                    DispatchMessageW(&messaggio);
                }
            }
        }
    }
    Ok(())
}
