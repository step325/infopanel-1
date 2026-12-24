//! What a saved panel needs for its driver to be built: a change of it means a
//! new driver, any other change is told to the one running.

use ip_model::{
    JlPanelModel, JonsboPanelModel, LianLiPanelModel, ThermalrightPanelModel,
    ThermaltakePanelModel, TuringPanelModel,
};
use ip_panels::jpeg_serial::JpegSerialModel;
use ip_panels::ms9132::Ms9132Kind;
use ip_panels::thermalright::ThermalrightModel;
use ip_panels::thermaltake::ThermaltakeModel;
use ip_panels::turing_serial::TuringSerialModel;
use ip_panels::{DesUsbModel, lianli, turing_usb};

/// The driver of one panel.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Spec {
    Beada {
        id: String,
    },
    TuringUsb {
        model: &'static DesUsbModel,
        id: String,
    },
    TuringSerial {
        model: TuringSerialModel,
        id: String,
        port: String,
    },
    LianLi {
        model: &'static DesUsbModel,
        id: String,
    },
    Thermalright {
        /// `None` for `Unknown`: the panel says which it is.
        model: Option<&'static ThermalrightModel>,
        id: String,
        location: String,
    },
    Thermaltake {
        model: &'static ThermaltakeModel,
        id: String,
    },
    Jpeg {
        model: JpegSerialModel,
        id: String,
        port: String,
    },
    Bridge {
        kind: Ms9132Kind,
        id: String,
    },
    /// No driver for the model saved: not to be tried (`TuringPanelTask.cs:55`).
    Unsupported(String),
}

fn unsupported(model: &str) -> Spec {
    Spec::Unsupported(format!("Unsupported model: {model:?}"))
}

/// The USB or the serial driver of a Turing panel, by its model (`TPT:40-58`).
pub(crate) fn turing(model: &TuringPanelModel, id: &str, port: &str) -> Spec {
    let name = model.as_xml();
    let id = id.to_owned();
    if let Some(model) = turing_usb::MODELS.iter().find(|m| m.enum_name == name) {
        return Spec::TuringUsb { model, id };
    }
    let serial = TuringSerialModel::from_enum_name(name);
    serial.map_or_else(
        || unsupported(name),
        |model| Spec::TuringSerial {
            model,
            id,
            port: port.to_owned(),
        },
    )
}

pub(crate) fn lian_li(model: &LianLiPanelModel, id: &str) -> Spec {
    let name = model.as_xml();
    let found = lianli::MODELS.iter().find(|m| m.enum_name == name);
    found.map_or_else(
        || unsupported(name),
        |model| Spec::LianLi {
            model,
            id: id.to_owned(),
        },
    )
}

pub(crate) fn thermalright(model: &ThermalrightPanelModel, id: &str, location: &str) -> Spec {
    Spec::Thermalright {
        model: ThermalrightModel::from_enum_name(model.as_xml()),
        id: id.to_owned(),
        location: location.to_owned(),
    }
}

pub(crate) fn thermaltake(model: &ThermaltakePanelModel, id: &str) -> Spec {
    let name = model.as_xml();
    ThermaltakeModel::from_enum_name(name).map_or_else(
        || unsupported(name),
        |model| Spec::Thermaltake {
            model,
            id: id.to_owned(),
        },
    )
}

fn jpeg(name: &str, id: &str, port: &str) -> Spec {
    JpegSerialModel::from_enum_name(name).map_or_else(
        || unsupported(name),
        |model| Spec::Jpeg {
            model,
            id: id.to_owned(),
            port: port.to_owned(),
        },
    )
}

pub(crate) fn jl(model: &JlPanelModel, id: &str, port: &str) -> Spec {
    jpeg(model.as_xml(), id, port)
}

/// The DS339 is behind an MS9132 bridge, the DS916 on a serial port (`JPDT:52`).
pub(crate) fn jonsbo(model: &JonsboPanelModel, id: &str, port: &str) -> Spec {
    match model {
        JonsboPanelModel::DS339 => Spec::Bridge {
            kind: Ms9132Kind::Ds339,
            id: id.to_owned(),
        },
        other => jpeg(other.as_xml(), id, port),
    }
}
