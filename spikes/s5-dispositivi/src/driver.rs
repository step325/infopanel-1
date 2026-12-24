//! Driver di ogni nodo USB, comprese le singole interfacce dei dispositivi composti
//! (per quelle nusb dice solo «usbccgp»).

use std::error::Error;

use windows::{
    Win32::Devices::DeviceAndDriverInstallation::*,
    core::{Result as Esito, w},
};

use crate::comune::Rapporto;

fn testo(utf16: &[u16]) -> String {
    let fine = utf16.iter().position(|c| *c == 0).unwrap_or(utf16.len());
    String::from_utf16_lossy(&utf16[..fine])
}

fn proprieta(lista: HDEVINFO, dato: &SP_DEVINFO_DATA, quale: SETUP_DI_REGISTRY_PROPERTY) -> String {
    let mut byte = [0u8; 1024];
    // SAFETY: lista e dato vengono dall'enumerazione in corso; il buffer è locale.
    let esito = unsafe {
        SetupDiGetDeviceRegistryPropertyW(lista, dato, quale, None, Some(&mut byte), None)
    };
    if esito.is_err() {
        // La proprietà può mancare (per esempio nessun driver installato).
        return "-".to_owned();
    }
    let utf16: Vec<u16> = byte
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| u16::from_le_bytes(*c))
        .collect();
    testo(&utf16)
}

fn istanza(lista: HDEVINFO, dato: &SP_DEVINFO_DATA) -> Esito<String> {
    let mut nome = [0u16; 512];
    // SAFETY: come sopra.
    unsafe { SetupDiGetDeviceInstanceIdW(lista, dato, Some(&mut nome), None)? };
    Ok(testo(&nome))
}

pub fn nodi_usb(rapporto: &Rapporto) -> Result<usize, Box<dyn Error>> {
    // SAFETY: enumeratore costante; la lista viene distrutta a fine funzione.
    let lista =
        unsafe { SetupDiGetClassDevsW(None, w!("USB"), None, DIGCF_PRESENT | DIGCF_ALLCLASSES)? };
    let mut n = 0;
    loop {
        let mut dato = SP_DEVINFO_DATA {
            cbSize: size_of::<SP_DEVINFO_DATA>() as u32,
            ..Default::default()
        };
        // SAFETY: cbSize impostato; l'errore segnala la fine dell'elenco.
        if unsafe { SetupDiEnumDeviceInfo(lista, n, &mut dato) }.is_err() {
            break;
        }
        n += 1;
        match istanza(lista, &dato) {
            Ok(id) => rapporto.riga(id),
            Err(errore) => rapporto.riga(format!("ERRORE id istanza: {errore}")),
        }
        rapporto.riga(format!(
            "  driver (servizio): {} | classe: {} | descrizione: {} | nome: {}",
            proprieta(lista, &dato, SPDRP_SERVICE),
            proprieta(lista, &dato, SPDRP_CLASS),
            proprieta(lista, &dato, SPDRP_DEVICEDESC),
            proprieta(lista, &dato, SPDRP_FRIENDLYNAME)
        ));
    }
    // SAFETY: la lista è valida e non viene più usata.
    unsafe { SetupDiDestroyDeviceInfoList(lista)? };
    Ok(n as usize)
}
