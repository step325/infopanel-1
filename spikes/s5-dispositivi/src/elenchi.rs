//! Elenchi presi dalle tre librerie che il programma vero userà.

use std::error::Error;

use nusb::MaybeFuture;
use serialport::SerialPortType;

use crate::{comune::Rapporto, o_trattino};

pub type Sezione = fn(&Rapporto) -> Result<usize, Box<dyn Error>>;

pub fn usb(rapporto: &Rapporto) -> Result<usize, Box<dyn Error>> {
    let mut n = 0;
    for d in nusb::list_devices().wait()? {
        n += 1;
        rapporto.riga(format!(
            "VID {:04X} PID {:04X} classe {:02X}/{:02X}/{:02X} driver: {}",
            d.vendor_id(),
            d.product_id(),
            d.class(),
            d.subclass(),
            d.protocol(),
            o_trattino(d.driver())
        ));
        rapporto.riga(format!(
            "  produttore: {} | prodotto: {} | seriale: {}",
            o_trattino(d.manufacturer_string()),
            o_trattino(d.product_string()),
            o_trattino(d.serial_number())
        ));
        rapporto.riga(format!("  istanza: {}", d.instance_id().to_string_lossy()));
        for i in d.interfaces() {
            rapporto.riga(format!(
                "  interfaccia {}: classe {:02X}/{:02X}/{:02X} {}",
                i.interface_number(),
                i.class(),
                i.subclass(),
                i.protocol(),
                o_trattino(i.interface_string())
            ));
        }
    }
    Ok(n)
}

pub fn hid(rapporto: &Rapporto) -> Result<usize, Box<dyn Error>> {
    let api = hidapi::HidApi::new()?;
    let mut n = 0;
    for d in api.device_list() {
        n += 1;
        rapporto.riga(format!(
            "VID {:04X} PID {:04X} usage page {:04X} usage {:04X} interfaccia {}",
            d.vendor_id(),
            d.product_id(),
            d.usage_page(),
            d.usage(),
            d.interface_number()
        ));
        rapporto.riga(format!(
            "  produttore: {} | prodotto: {} | seriale: {}",
            o_trattino(d.manufacturer_string()),
            o_trattino(d.product_string()),
            o_trattino(d.serial_number())
        ));
        rapporto.riga(format!("  percorso: {}", d.path().to_string_lossy()));
    }
    Ok(n)
}

pub fn seriali(rapporto: &Rapporto) -> Result<usize, Box<dyn Error>> {
    let porte = serialport::available_ports()?;
    for porta in &porte {
        let dettagli = match &porta.port_type {
            SerialPortType::UsbPort(u) => format!(
                "USB VID {:04X} PID {:04X} produttore: {} | prodotto: {} | seriale: {}",
                u.vid,
                u.pid,
                o_trattino(u.manufacturer.as_deref()),
                o_trattino(u.product.as_deref()),
                o_trattino(u.serial_number.as_deref())
            ),
            SerialPortType::PciPort => "PCI".to_owned(),
            SerialPortType::BluetoothPort => "Bluetooth".to_owned(),
            SerialPortType::Unknown => "tipo sconosciuto".to_owned(),
        };
        rapporto.riga(format!("{}: {dettagli}", porta.port_name));
    }
    Ok(porte.len())
}
